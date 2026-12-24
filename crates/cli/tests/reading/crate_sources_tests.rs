// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::reading::crate_sources::CrateSources;
use mudball4rust_cli::reading::source_text::SourceText;

fn import(from: usize, to: usize) -> Dependency {
    Dependency {
        from,
        to,
        kind: DependencyKind::Import,
    }
}

fn sources(files: &[(&str, &str)]) -> CrateSources {
    CrateSources::new(
        String::new(),
        files
            .iter()
            .map(|(path, text)| SourceText {
                path: String::from(*path),
                text: String::from(*text),
            })
            .collect(),
    )
}

#[test]
fn read_counts_the_crate_s_traits_and_types() {
    // Arrange
    let crate_sources = sources(&[
        ("lib.rs", "pub mod a;"),
        (
            "a.rs",
            "pub trait Port {}\npub struct One;\npub enum Two { X }",
        ),
    ]);

    // Act
    let read = crate_sources.read().expect("every file parses");

    // Assert
    assert_eq!(
        read.counts,
        TypeCount {
            traits: 1,
            types: 2
        }
    );
}

#[test]
fn read_of_a_file_that_does_not_parse_fails_naming_it() {
    // Arrange
    let crate_sources = sources(&[("lib.rs", "pub mod a;"), ("a.rs", "fn (")]);

    // Act
    let failure = crate_sources.read();

    // Assert
    assert!(matches!(
        failure,
        Err(RunFailure::Unparsable { path, .. }) if path == "a.rs"
    ));
}

#[test]
fn read_of_a_use_line_naming_an_item_targets_the_item_s_module_file() {
    // Arrange
    let crate_sources = sources(&[
        ("lib.rs", "pub mod model;\npub mod traits;"),
        ("model/mod.rs", "pub mod record;"),
        ("model/record.rs", "pub struct Record;"),
        ("traits/mod.rs", "pub mod store;"),
        ("traits/store.rs", "use crate::model::record::Record;"),
    ]);

    // Act
    let read = crate_sources.read().expect("every file parses");

    // Assert
    assert_eq!(
        read.graph.nodes,
        vec![
            String::from("model/record.rs"),
            String::from("traits/store.rs")
        ]
    );
    assert_eq!(read.graph.dependencies, vec![import(1, 0)]);
}

#[test]
fn read_of_an_import_of_the_file_s_own_module_is_no_dependency() {
    // Arrange
    let crate_sources = sources(&[
        ("lib.rs", "pub mod a;\npub mod b;"),
        (
            "a.rs",
            "mod inner { pub struct X; }\nuse self::inner::X;\nuse crate::b::B;\nuse crate::b::C;",
        ),
        ("b.rs", "pub struct B;\npub struct C;"),
    ]);

    // Act
    let read = crate_sources.read().expect("every file parses");

    // Assert
    assert_eq!(read.graph.dependencies, vec![import(0, 1)]);
}

#[test]
fn read_of_lib_rs_and_mod_rs_registers_modules_without_an_import() {
    // Arrange
    let crate_sources = sources(&[
        (
            "lib.rs",
            "pub mod model;\nuse crate::model::record::Record;",
        ),
        (
            "model/mod.rs",
            "pub mod record;\nuse crate::model::record::Record;",
        ),
        (
            "model/record.rs",
            "pub struct Record;\nuse crate::model::Thing;",
        ),
    ]);

    // Act
    let read = crate_sources.read().expect("every file parses");

    // Assert
    assert_eq!(read.graph.nodes, vec![String::from("model/record.rs")]);
    assert!(read.graph.dependencies.is_empty());
}

#[test]
fn read_weighs_each_file_by_its_functions_and_at_least_one() {
    // Arrange
    let crate_sources = sources(&[
        ("lib.rs", "pub mod a;\npub mod b;\nfn ignored() {}"),
        ("a.rs", "pub struct A;"),
        ("b.rs", "fn one() {}\nfn two() {}\nfn three() {}"),
    ]);

    // Act
    let read = crate_sources.read().expect("every file parses");

    // Assert
    assert_eq!(read.graph.weights, vec![1, 3]);
}
