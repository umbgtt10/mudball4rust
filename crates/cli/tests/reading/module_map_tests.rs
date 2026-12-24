// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::reading::module_map::ModuleMap;

fn crate_files() -> ModuleMap {
    ModuleMap::new(&[
        String::from("lib.rs"),
        String::from("model/mod.rs"),
        String::from("model/record.rs"),
        String::from("parts.rs"),
        String::from("parts/piece.rs"),
    ])
}

fn segments(path: &[&str]) -> Vec<String> {
    path.iter().map(|segment| String::from(*segment)).collect()
}

#[test]
fn file_of_a_path_ending_at_a_mod_rs_is_none() {
    // Arrange
    let map = crate_files();

    // Act
    let file = map.file_of(&segments(&["model", "Thing"]));

    // Assert
    assert_eq!(file, None);
}

#[test]
fn file_of_a_path_outside_the_crate_is_none() {
    // Arrange
    let map = crate_files();

    // Act
    let file = map.file_of(&segments(&["serde", "Value"]));

    // Assert
    assert_eq!(file, None);
}

#[test]
fn file_of_an_item_s_path_is_the_longest_prefix_that_is_a_module_file() {
    // Arrange
    let map = crate_files();

    // Act
    let files = [
        map.file_of(&segments(&["model", "record", "Record"])),
        map.file_of(&segments(&["parts", "piece", "Piece", "new"])),
        map.file_of(&segments(&["parts", "Parts"])),
    ];

    // Assert
    assert_eq!(
        files,
        [
            Some(String::from("model/record.rs")),
            Some(String::from("parts/piece.rs")),
            Some(String::from("parts.rs")),
        ]
    );
}

#[test]
fn module_of_each_kind_of_file_is_its_path_less_lib_main_and_mod() {
    // Arrange
    let map = crate_files();

    // Act
    let modules = [
        map.module_of("lib.rs"),
        map.module_of("main.rs"),
        map.module_of("model/mod.rs"),
        map.module_of("model/record.rs"),
    ];

    // Assert
    assert_eq!(
        modules,
        [
            Vec::<String>::new(),
            Vec::new(),
            segments(&["model"]),
            segments(&["model", "record"]),
        ]
    );
}

#[test]
fn nodes_leave_out_the_crate_root_and_every_mod_rs() {
    // Arrange
    let map = crate_files();

    // Act
    let nodes = map.nodes();

    // Assert
    assert_eq!(
        nodes,
        segments(&["model/record.rs", "parts.rs", "parts/piece.rs"])
    );
}
