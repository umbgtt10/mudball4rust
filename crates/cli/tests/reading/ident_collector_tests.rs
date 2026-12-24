// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::reading::function_use::FunctionUse;
use mudball4rust_cli::reading::ident_collector::IdentCollector;
use std::collections::BTreeSet;
use syn::parse_file;

fn names(words: &[&str]) -> BTreeSet<String> {
    words.iter().map(|word| String::from(*word)).collect()
}

#[test]
fn uses_of_a_file_keep_each_function_apart_from_the_rest_and_leave_out_its_imports() {
    // Arrange
    let syntax = parse_file(concat!(
        "use crate::b::Bee;\n",
        "pub struct Hub { parts: Parts }\n",
        "impl Hub {\n",
        "    pub fn start(&self) -> Bee { self.parts.ready(); helper!(Wasp, inner(1)) }\n",
        "    fn quiet() {}\n",
        "}\n",
        "pub fn alone() { fn nested() {} }\n",
    ))
    .expect("the text is Rust");

    // Act
    let uses = IdentCollector::default().uses(&syntax);

    // Assert
    assert_eq!(
        uses.functions,
        vec![
            FunctionUse {
                name: String::from("start"),
                idents: names(&[
                    "Bee", "Wasp", "helper", "inner", "parts", "ready", "self", "start"
                ]),
            },
            FunctionUse {
                name: String::from("quiet"),
                idents: names(&["quiet"]),
            },
            FunctionUse {
                name: String::from("alone"),
                idents: names(&["alone", "nested"]),
            },
        ]
    );
    assert_eq!(uses.others, names(&["Hub", "Parts", "parts"]));
    assert_eq!(uses.imports, Vec::new());
}

#[test]
fn uses_of_a_file_name_its_items_and_their_fields() {
    // Arrange
    let syntax = parse_file(concat!(
        "pub struct Hub { parts: Parts, count: u8 }\n",
        "pub struct Pair(u8, u8);\n",
        "pub enum Mode { On }\n",
        "pub trait Port { fn one(&self); }\n",
        "pub type Alias = u8;\n",
        "pub const LIMIT: u8 = 1;\n",
        "pub static NAME: &str = \"n\";\n",
        "pub union Bits { a: u8 }\n",
    ))
    .expect("the text is Rust");

    // Act
    let uses = IdentCollector::default().uses(&syntax);

    // Assert
    assert_eq!(
        uses.items,
        names(&[
            "Alias", "Bits", "Hub", "LIMIT", "Mode", "NAME", "Pair", "Port"
        ])
    );
    assert_eq!(uses.fields, names(&["a", "count", "parts"]));
}
