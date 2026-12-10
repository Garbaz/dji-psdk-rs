//! Adds zerocopy's derives to the plain-data structs and unions in
//! bindgen's output, so that safe code can read them from bytes
//! (`FromBytes`). Used by the build script when it generates bindings.
//!
//! bindgen's derive callback only sees a type's name, not its fields, and
//! does not run for its own helper types (`__BindgenBitfieldUnit`). So the
//! finished output is parsed instead, and the derive is inserted as a line
//! of its own above each eligible type: the rest of the file stays as
//! bindgen wrote it.
//!
//! A type is eligible if every field is plain data: a primitive integer or
//! float, an array of plain data, or another eligible type, following type
//! aliases (C enums are aliases of integers, as `type` or `use ... as`). Pointers, `bool`, function
//! pointers and bindgen's other helper types are not.

use std::collections::{HashMap, HashSet};

use syn::{GenericArgument, Item, PathArguments, Type, UseTree};

/// The line inserted above each eligible type.
pub const DERIVE: &str =
    "#[derive(zerocopy::FromBytes, zerocopy::Immutable, zerocopy::KnownLayout)]";

/// Primitive types (also as `::std::os::raw::*` / `::core::ffi::*` C
/// types) for which every bit pattern is a valid value.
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

struct Record {
    /// Line (1-based) of the `struct`/`union` keyword.
    line: usize,
    generics: HashSet<String>,
    fields: Vec<Type>,
}

/// Returns `src` with [`DERIVE`] inserted above every eligible type.
pub fn add_zerocopy_derives(src: &str) -> String {
    let file = syn::parse_file(src).expect("bindgen's output parses");
    let mut aliases = HashMap::new();
    let mut records = HashMap::new();
    for item in file.items {
        let (name, line, generics, fields) = match item {
            Item::Type(t) => {
                aliases.insert(t.ident.to_string(), *t.ty);
                continue;
            }
            // bindgen writes some typedefs of enums as `pub use self::A as B;`.
            Item::Use(u) => {
                add_use_aliases(&u.tree, &mut aliases);
                continue;
            }
            Item::Struct(s) => (s.ident, s.struct_token.span, s.generics, s.fields),
            Item::Union(u) => (
                u.ident,
                u.union_token.span,
                u.generics,
                syn::Fields::Named(u.fields),
            ),
            _ => continue,
        };
        let generics = generics
            .type_params()
            .map(|p| p.ident.to_string())
            .collect();
        let record = Record {
            line: line.start().line,
            generics,
            fields: fields.into_iter().map(|f| f.ty).collect(),
        };
        records.insert(name.to_string(), record);
    }

    // Start from all types and drop those with a non-plain field until
    // nothing changes (types can contain each other in any order).
    let mut eligible: HashSet<&str> = records.keys().map(String::as_str).collect();
    loop {
        let before = eligible.len();
        let keep: HashSet<&str> = eligible
            .iter()
            .copied()
            .filter(|name| {
                let r = &records[*name];
                let ctx = Ctx {
                    aliases: &aliases,
                    eligible: &eligible,
                    generics: &r.generics,
                };
                r.fields.iter().all(|ty| ctx.plain(ty))
            })
            .collect();
        eligible = keep;
        if eligible.len() == before {
            break;
        }
    }

    let lines: HashSet<usize> = eligible.iter().map(|name| records[*name].line).collect();
    let mut out = String::with_capacity(src.len() + lines.len() * (DERIVE.len() + 1));
    for (i, line) in src.split_inclusive('\n').enumerate() {
        if lines.contains(&(i + 1)) {
            out.push_str(DERIVE);
            out.push('\n');
        }
        out.push_str(line);
    }
    out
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
    eligible: &'a HashSet<&'a str>,
    /// Type parameters of the type being checked; the derive bounds them.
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
                    self.eligible.contains(name.as_str())
                }
            }
            _ => false,
        }
    }
}
