// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::folder_figure::FolderFigure;
use mudball4rust::figures::folder_figures::FolderFigures;
use mudball4rust::folders::entry::Entry;
use mudball4rust::folders::entry_graph::EntryGraph;
use mudball4rust::folders::entry_link::EntryLink;

fn entry(name: &str, own: bool) -> Entry {
    Entry {
        name: String::from(name),
        own,
    }
}

fn link(from: usize, to: usize) -> EntryLink {
    EntryLink {
        from,
        to,
        dependency: 0,
        refused: false,
    }
}

#[test]
fn figures_name_every_folder_in_the_order_given() {
    // Arrange
    let graphs = [
        EntryGraph {
            folder: String::new(),
            entries: vec![entry("a.rs", true)],
            links: Vec::new(),
        },
        EntryGraph {
            folder: String::from("parts"),
            entries: vec![entry("b.rs", true)],
            links: Vec::new(),
        },
    ];

    // Act
    let figures = FolderFigures::new(&graphs).figures();

    // Assert
    assert_eq!(
        figures,
        vec![
            FolderFigure {
                folder: String::new(),
                nccd: 1.0
            },
            FolderFigure {
                folder: String::from("parts"),
                nccd: 1.0
            },
        ]
    );
}

#[test]
fn figures_of_a_folder_of_two_entries_one_on_the_other_divide_its_ccd_by_the_tree_s() {
    // Arrange
    let graphs = [EntryGraph {
        folder: String::from("src"),
        entries: vec![entry("lib.rs", true), entry("parts", false)],
        links: vec![link(0, 1)],
    }];

    // Act
    let figures = FolderFigures::new(&graphs).figures();

    // Assert
    assert_eq!(figures.len(), 1);
    assert_eq!(figures[0].folder, "src");
    assert!((figures[0].nccd - 3.0 / (3.0 * 3f64.log2() - 2.0)).abs() < 1e-9);
}
