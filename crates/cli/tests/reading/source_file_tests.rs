// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::reading::item_counts::ItemCounts;
use mudball4rust_cli::reading::module_map::ModuleMap;
use mudball4rust_cli::reading::named_import::NamedImport;
use mudball4rust_cli::reading::source_file::SourceFile;

fn paths(paths: &[&[&str]]) -> Vec<Vec<String>> {
    paths
        .iter()
        .map(|path| path.iter().map(|segment| String::from(*segment)).collect())
        .collect()
}

fn read(module: &[&str], text: &str) -> Vec<Vec<String>> {
    let module: Vec<String> = module
        .iter()
        .map(|segment| String::from(*segment))
        .collect();
    SourceFile::parse("a.rs", text)
        .expect("the text is Rust")
        .read(&module)
}

#[test]
fn count_of_a_file_s_functions_includes_methods_and_associated_functions() {
    // Arrange
    let file = SourceFile::parse(
        "a.rs",
        "fn free() {}\n         pub struct Store;\n         pub enum Kind { One }\n         impl Store { pub fn new() -> Self { Self } fn method(&self) {} }\n         pub trait Port { fn declared(&self); fn defaulted(&self) {} }\n",
    )
    .expect("the text is Rust");

    // Act
    let counts = file.count();

    // Assert
    assert_eq!(
        counts,
        ItemCounts {
            functions: 5,
            traits: 1,
            types: 2
        }
    );
}

#[test]
fn parse_of_text_that_is_not_rust_fails_naming_the_file() {
    // Arrange & Act
    let failure = SourceFile::parse("broken.rs", "fn (");

    // Assert
    assert!(matches!(
        failure,
        Err(RunFailure::Unparsable { path, .. }) if path == "broken.rs"
    ));
}

#[test]
fn read_of_a_glob_import_names_its_module() {
    // Arrange & Act
    let read = read(&["a"], "use crate::b::*;");

    // Assert
    assert_eq!(read, paths(&[&["b"]]));
}

#[test]
fn read_of_a_renamed_import_names_the_original() {
    // Arrange & Act
    let read = read(&["a"], "use crate::b::Bee as B;");

    // Assert
    assert_eq!(read, paths(&[&["b", "Bee"]]));
}

#[test]
fn read_of_a_self_path_stays_in_the_file_s_module() {
    // Arrange & Act
    let read = read(
        &["parts"],
        "use self::piece::Piece;\nuse crate::b::{self, B};",
    );

    // Assert
    assert_eq!(
        read,
        paths(&[&["parts", "piece", "Piece"], &["b"], &["b", "B"]])
    );
}

#[test]
fn read_of_a_super_path_above_the_root_is_left_out() {
    // Arrange & Act
    let read = read(&[], "use super::b::B;");

    // Assert
    assert!(read.is_empty());
}

#[test]
fn read_of_a_super_path_resolves_from_the_file_s_own_module() {
    // Arrange & Act
    let read = read(
        &["parts", "piece"],
        "use super::other::Other;\nuse super::super::model::Model;",
    );

    // Assert
    assert_eq!(
        read,
        paths(&[&["parts", "other", "Other"], &["model", "Model"]])
    );
}

#[test]
fn read_of_a_use_line_with_nested_braces_names_every_target_module() {
    // Arrange & Act
    let read = read(&["a"], "use crate::{b::B, c::{C, d::D}};");

    // Assert
    assert_eq!(read, paths(&[&["b", "B"], &["c", "C"], &["c", "d", "D"]]));
}

#[test]
fn read_of_an_extern_path_is_left_out() {
    // Arrange & Act
    let read = read(&["a"], "use std::fmt::Debug;\nuse serde_json::Value;");

    // Assert
    assert!(read.is_empty());
}

#[test]
fn read_of_an_import_behind_a_cfg_is_kept() {
    // Arrange & Act
    let read = read(&["a"], "#[cfg(feature = \"never\")]\nuse crate::b::B;");

    // Assert
    assert_eq!(read, paths(&[&["b", "B"]]));
}

#[test]
fn read_of_an_import_inside_a_function_is_kept() {
    // Arrange & Act
    let read = read(&["a"], "fn f() { use crate::b::B; }");

    // Assert
    assert_eq!(read, paths(&[&["b", "B"]]));
}

#[test]
fn read_of_an_import_inside_an_inline_module_resolves_super_from_it() {
    // Arrange & Act
    let read = read(
        &["a"],
        "mod inner { use super::super::b::B; }\nmod declared;",
    );

    // Assert
    assert_eq!(read, paths(&[&["b", "B"]]));
}

#[test]
fn uses_of_a_file_name_each_import_of_one_of_its_crate_s_files_by_its_last_segment() {
    // Arrange
    let source = SourceFile::parse(
        "x/hub.rs",
        concat!(
            "use crate::b::Bee;\nuse super::c::{Cat, d::Dog};\nuse std::fmt::Debug;\n",
            "use crate::Root;\nuse crate::{self};\npub fn f() {}\n",
        ),
    )
    .expect("the text is Rust");
    let map = ModuleMap::new(&[
        String::from("b.rs"),
        String::from("x/c.rs"),
        String::from("x/c/d.rs"),
        String::from("x/hub.rs"),
    ]);

    // Act
    let uses = source.uses(&map.module_of("x/hub.rs"), &map);

    // Assert
    assert_eq!(
        uses.imports,
        vec![
            NamedImport {
                name: String::from("Bee"),
                node: String::from("b.rs"),
            },
            NamedImport {
                name: String::from("Cat"),
                node: String::from("x/c.rs"),
            },
            NamedImport {
                name: String::from("Dog"),
                node: String::from("x/c/d.rs"),
            },
        ]
    );
    assert_eq!(uses.functions.len(), 1);
}
