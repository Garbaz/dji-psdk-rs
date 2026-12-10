//! Adds zerocopy's derives to the plain-data structs and unions in
//! bindgen's output, so that safe code can read them from bytes
//! (`FromBytes`). Used by the build script when it generates bindings.
//!
//! bindgen's derive callback only sees a type's name, not its fields, and
//! does not run for its own helper types (`__BindgenBitfieldUnit`). So the
//! derives are added to bindgen's output, parsed with syn.
//!
//! A type is eligible if every field is plain data: a primitive integer or
//! float, an array of plain data, or another eligible type, following type
//! aliases (C enums are aliases of integers, as `type` or `use ... as`).
//! Pointers, `bool`, function pointers and bindgen's other helper types are
//! not. Mistakes cannot make the bindings unsound: zerocopy's derives check
//! every field themselves, so a wrongly eligible type fails to compile.
//!
//! This is a stopgap: zerocopy's `#[zerocopy(on_error = "skip")]` does the
//! same (it derives where possible) but is unstable as of zerocopy 0.8.66.
//! Once it is stable, bindgen's `with_derive_custom_struct`/`_union` with a
//! wildcard can add the derives instead, as the Linux kernel does with its
//! `MaybeZeroable`.

use std::collections::{HashMap, HashSet};

use syn::{Attribute, GenericArgument, Item, PathArguments, Type, UseTree, parse_quote};

/// The primitive types for which every bit pattern is valid, also under
/// their `::std::os::raw::*` and `::core::ffi::*` names.
const PRIMITIVES: &[&str] = &[
    "u8",
    "u16",
    "u32",
    "u64",
    "u128",
    "usize",
    "i8",
    "i16",
    "i32",
    "i64",
    "i128",
    "isize",
    "f32",
    "f64",
    "c_char",
    "c_schar",
    "c_uchar",
    "c_short",
    "c_ushort",
    "c_int",
    "c_uint",
    "c_long",
    "c_ulong",
    "c_longlong",
    "c_ulonglong",
    "c_float",
    "c_double",
];

struct Record<'a> {
    /// Type parameters; the derive bounds them, so they count as plain data.
    generics: HashSet<String>,
    fields: Vec<&'a Type>,
}

/// Adds zerocopy's `FromBytes`, `Immutable` and `KnownLayout` derives to
/// every eligible struct and union of `file`.
pub fn add_zerocopy_derives(file: &mut syn::File) {
    let eligible = eligible_types(file);
    let derive: Attribute = parse_quote! {
        #[derive(zerocopy::FromBytes, zerocopy::Immutable, zerocopy::KnownLayout)]
    };
    for item in &mut file.items {
        let (name, attrs) = match item {
            Item::Struct(s) => (&s.ident, &mut s.attrs),
            Item::Union(u) => (&u.ident, &mut u.attrs),
            _ => continue,
        };
        if eligible.contains(&name.to_string()) {
            attrs.push(derive.clone());
        }
    }
}

fn eligible_types(file: &syn::File) -> HashSet<String> {
    let mut aliases = HashMap::new();
    let mut records = HashMap::new();
    for item in &file.items {
        let (name, generics, fields) = match item {
            Item::Type(t) => {
                aliases.insert(t.ident.to_string(), (*t.ty).clone());
                continue;
            }
            // bindgen writes some typedefs of enums as `pub use self::A as B;`.
            Item::Use(u) => {
                add_use_aliases(&u.tree, &mut aliases);
                continue;
            }
            Item::Struct(s) => (&s.ident, &s.generics, s.fields.iter()),
            Item::Union(u) => (&u.ident, &u.generics, u.fields.named.iter()),
            _ => continue,
        };
        let generics = generics
            .type_params()
            .map(|p| p.ident.to_string())
            .collect();
        let fields = fields.map(|f| &f.ty).collect();
        records.insert(name.to_string(), Record { generics, fields });
    }

    // Start from all types and drop those with a non-plain field until
    // nothing changes (types can contain each other in any order).
    let mut eligible: HashSet<String> = records.keys().cloned().collect();
    loop {
        let keep: HashSet<String> = eligible
            .iter()
            .filter(|name| {
                let r = &records[*name];
                let ctx = Ctx {
                    aliases: &aliases,
                    eligible: &eligible,
                    generics: &r.generics,
                };
                r.fields.iter().all(|ty| ctx.plain(ty))
            })
            .cloned()
            .collect();
        if keep.len() == eligible.len() {
            return eligible;
        }
        eligible = keep;
    }
}

fn add_use_aliases(tree: &UseTree, aliases: &mut HashMap<String, Type>) {
    match tree {
        UseTree::Path(p) => add_use_aliases(&p.tree, aliases),
        UseTree::Rename(r) => {
            let target = syn::parse_str(&r.ident.to_string()).expect("an identifier is a type");
            aliases.insert(r.rename.to_string(), target);
        }
        UseTree::Group(g) => g.items.iter().for_each(|t| add_use_aliases(t, aliases)),
        UseTree::Name(_) | UseTree::Glob(_) => {}
    }
}

struct Ctx<'a> {
    aliases: &'a HashMap<String, Type>,
    eligible: &'a HashSet<String>,
    generics: &'a HashSet<String>,
}

impl Ctx<'_> {
    fn plain(&self, ty: &Type) -> bool {
        match ty {
            Type::Array(a) => self.plain(&a.elem),
            Type::Path(p) if p.qself.is_none() => {
                let last = p.path.segments.last().expect("a path has a segment");
                let name = last.ident.to_string();
                let args_plain = match &last.arguments {
                    PathArguments::None => true,
                    PathArguments::AngleBracketed(args) => args.args.iter().all(|a| match a {
                        GenericArgument::Type(t) => self.plain(t),
                        _ => false,
                    }),
                    PathArguments::Parenthesized(_) => false,
                };
                if !args_plain {
                    false
                } else if PRIMITIVES.contains(&name.as_str()) || self.generics.contains(&name) {
                    true
                } else if let Some(target) = self.aliases.get(&name) {
                    self.plain(target)
                } else {
                    self.eligible.contains(&name)
                }
            }
            _ => false,
        }
    }
}
