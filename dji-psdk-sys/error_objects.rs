//! Turns DJI's `DJI_ERROR_OBJECTS` macro from `dji_error.h`, a table of
//! `{code, description, suggestion}` initializers, into Rust. Used by the
//! build script when it generates bindings.
//!
//! The C preprocessor expands the macro (`error_objects.c`), as openssl-sys
//! reads OpenSSL's macros with its `expando.c`. The codes in the expansion
//! are names of `DjiErrorCode` enumerators, so the output names their
//! bindings, and rustc checks that each exists.
//!
//! The strings are C literals. proc-macro2's lexer finds each one, as a C
//! and a Rust string literal end at the same `"`. cexpr, bindgen's C literal
//! parser, decodes them, and proc-macro2 writes them as Rust literals.
//!
//! Only the codes and the strings are used, so the preprocessor is the
//! host's: the output does not depend on the target.

use std::fs;
use std::path::Path;

use proc_macro2::{Delimiter, Literal, TokenStream, TokenTree};

const MARKER: &str = "RUST_DJI_ERROR_OBJECTS";

/// Expands `DJI_ERROR_OBJECTS` with the headers in `include_dir` and writes
/// the table to `out`.
pub fn generate(manifest_dir: &Path, include_dir: &Path, out: &Path) {
    let source = manifest_dir.join("error_objects.c");
    println!("cargo::rerun-if-changed={}", source.display());
    let host = std::env::var("HOST").unwrap();
    let expanded = cc::Build::new()
        .target(&host)
        .host(&host)
        .cargo_metadata(false)
        .include(include_dir)
        .file(&source)
        .try_expand()
        .unwrap_or_else(|e| panic!("preprocessing error_objects.c failed: {e}"));
    let expanded = String::from_utf8(expanded).expect("dji_error.h should be UTF-8");
    let (_, table) = expanded
        .split_once(MARKER)
        .expect("the preprocessor output should contain the marker");
    let table: TokenStream = table
        .parse()
        .unwrap_or_else(|e| panic!("DJI_ERROR_OBJECTS should lex as tokens: {e}"));

    let mut items = String::new();
    for tree in table {
        match tree {
            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => {
                items.push_str(&item(g.stream()));
            }
            TokenTree::Punct(p) if p.as_char() == ',' => {}
            other => panic!("unexpected token in DJI_ERROR_OBJECTS: {other}"),
        }
    }
    let src = format!("pub static DJI_ERROR_OBJECTS: &[ErrorObject] = &[{items}];");
    let file = syn::parse_file(&src).expect("the error table should parse");
    let src = format!(
        "// Generated from DJI_ERROR_OBJECTS in dji_error.h by error_objects.rs.\n\n{}",
        prettyplease::unparse(&file)
    );
    fs::write(out, src).expect("OUT_DIR should be writable");
}

/// Returns the Rust for one `{code, description, suggestion}` initializer.
fn item(initializer: TokenStream) -> String {
    let fields: Vec<Vec<TokenTree>> = initializer
        .into_iter()
        .collect::<Vec<_>>()
        .split(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
        .map(<[_]>::to_vec)
        .collect();
    let [code, description, suggestion] = fields.as_slice() else {
        panic!("a DJI_ERROR_OBJECTS entry should have three fields: {fields:?}");
    };
    let code = match code.as_slice() {
        [TokenTree::Ident(name)] => name,
        _ => panic!("a DJI_ERROR_OBJECTS code should be an enumerator: {code:?}"),
    };
    let suggestion = match suggestion.as_slice() {
        [TokenTree::Ident(null)] if null == "NULL" => "None".to_owned(),
        literals => format!("Some({})", string(literals)),
    };
    format!(
        "ErrorObject {{ code: DjiErrorCode_{code} as T_DjiReturnCode, \
         description: {}, suggestion: {suggestion} }},",
        string(description)
    )
}

/// Decodes adjacent C string literals into one string, as C concatenates
/// them, and returns it as a Rust string literal.
fn string(literals: &[TokenTree]) -> Literal {
    let mut bytes = Vec::new();
    for t in literals {
        let TokenTree::Literal(l) = t else {
            panic!("expected a C string literal, found {t}");
        };
        match cexpr::literal::parse(l.to_string().as_bytes()) {
            Ok((_, cexpr::expr::EvalResult::Str(s))) => bytes.extend(s),
            _ => panic!("expected a C string literal, found {l}"),
        }
    }
    Literal::string(&String::from_utf8(bytes).expect("DJI's error strings should be UTF-8"))
}
