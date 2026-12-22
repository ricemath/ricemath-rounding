//! Each public function of the Rust crate has a wasm export, a JavaScript function and a type.
#![cfg(test)]

#[test]
fn every_public_function_has_export_javascript_and_type() {
    let sources = [
        include_str!("../../src/decimals.rs"),
        include_str!("../../src/figures.rs"),
        include_str!("../../src/multiple.rs"),
        include_str!("../../src/format.rs"),
    ];
    let exports = include_str!("../src/lib.rs");
    let javascript = include_str!("../js/index.js");
    let types = include_str!("../js/index.d.ts");
    let mut count = 0;
    for source in sources {
        for declaration in source.split("\npub fn ").skip(1) {
            let name = declaration.split(['<', '(']).next().unwrap_or("");
            let camel: String = name
                .split('_')
                .enumerate()
                .map(|(i, part)| {
                    if i == 0 {
                        part.to_owned()
                    } else {
                        part[..1].to_uppercase() + &part[1..]
                    }
                })
                .collect();
            assert!(exports.contains(&format!("fn rm_{name}(")), "export {name}");
            assert!(exports.contains(&format!("fn rm_{name}_f32(")) || name == "divide_rounded");
            assert!(
                javascript.contains(&format!("export function {camel}("))
                    || javascript.contains(&format!("export const {camel} =")),
                "js {camel}"
            );
            assert!(
                types.contains(&format!("function {camel}("))
                    || types.contains(&format!("const {camel}:")),
                "type {camel}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 6);
}
