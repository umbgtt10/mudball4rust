// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::entry::Entry;
use mudball4rust::folders::folder_projection::FolderProjection;
use mudball4rust::folders::scale::Scale;

fn entry(name: &str, own: bool) -> Entry {
    Entry {
        name: String::from(name),
        own,
    }
}

#[test]
fn folders_of_a_crate_hold_its_path_s_every_prefix() {
    // Arrange
    let projection = FolderProjection::new(Scale::Crates);

    // Act
    let folders = projection.folders_of("protocol/core/node");

    // Assert
    assert_eq!(
        folders,
        vec!["", "protocol", "protocol/core", "protocol/core/node"]
    );
}

#[test]
fn folders_of_a_file_hold_its_folder_s_every_prefix() {
    // Arrange
    let projection = FolderProjection::new(Scale::Files);

    // Act
    let folders = projection.folders_of("node/recovery/admission.rs");

    // Assert
    assert_eq!(folders, vec!["", "node", "node/recovery"]);
}

#[test]
fn placement_of_a_crate_depending_on_the_crate_enclosing_it_targets_the_folder_s_own_entry() {
    // Arrange
    let projection = FolderProjection::new(Scale::Crates);

    // Act
    let placement = projection.placement("tools/xtask/inner", "tools/xtask");

    // Assert
    assert_eq!(placement.folder, "tools/xtask");
    assert_eq!(placement.from, entry("inner", false));
    assert_eq!(placement.to, entry(".", true));
}

#[test]
fn placement_of_a_file_deep_in_a_subfolder_importing_its_parent_s_file_is_judged_at_the_parent() {
    // Arrange
    let projection = FolderProjection::new(Scale::Files);

    // Act
    let placement = projection.placement("node/recovery/deep/admission.rs", "node/node.rs");

    // Assert
    assert_eq!(placement.folder, "node");
    assert_eq!(placement.from, entry("recovery", false));
    assert_eq!(placement.to, entry("node.rs", true));
}

#[test]
fn placement_of_two_crates_is_judged_between_the_subfolders_holding_them() {
    // Arrange
    let projection = FolderProjection::new(Scale::Crates);

    // Act
    let placement = projection.placement("protocol/core/node", "protocol/adapters/store");

    // Assert
    assert_eq!(placement.folder, "protocol");
    assert_eq!(placement.from, entry("core", false));
    assert_eq!(placement.to, entry("adapters", false));
}

#[test]
fn placement_of_two_files_of_one_folder_is_between_two_own_files() {
    // Arrange
    let projection = FolderProjection::new(Scale::Files);

    // Act
    let placement = projection.placement("model/record.rs", "model/key.rs");

    // Assert
    assert_eq!(placement.folder, "model");
    assert_eq!(placement.from, entry("record.rs", true));
    assert_eq!(placement.to, entry("key.rs", true));
}
