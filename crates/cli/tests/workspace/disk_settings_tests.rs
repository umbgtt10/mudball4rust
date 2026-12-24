// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::disk_settings::DiskSettings;
use mudball4rust_cli::workspace::settings_store::SettingsStore;
use std::env::temp_dir;
use std::fs::remove_file;
use std::path::Path;
use std::process::id;

#[test]
fn text_of_a_file_that_is_absent_is_none() {
    // Arrange
    let settings = DiskSettings;

    // Act
    let text = settings.text(Path::new("/nowhere/mudball4rust.toml"));

    // Assert
    assert_eq!(text, Ok(None));
}

#[test]
fn text_of_a_folder_fails_naming_it() {
    // Arrange
    let settings = DiskSettings;
    let folder = temp_dir();

    // Act
    let failure = settings.text(&folder);

    // Assert
    assert!(
        matches!(failure, Err(RunFailure::Unreadable { .. })),
        "{failure:?}"
    );
}

#[test]
fn write_into_a_missing_folder_fails_naming_the_file() {
    // Arrange
    let settings = DiskSettings;

    // Act
    let failure = settings.write(Path::new("/nowhere/baseline.json"), "{}");

    // Assert
    assert!(matches!(
        failure,
        Err(RunFailure::Unwritable { path, .. }) if path == "/nowhere/baseline.json"
    ));
}

#[test]
fn write_then_text_of_a_file_gives_back_what_was_written() {
    // Arrange
    let settings = DiskSettings;
    let file = temp_dir().join(format!("mudball4rust-settings-{}.json", id()));

    // Act
    let written = settings.write(&file, "{}\n");
    let text = settings.text(&file);

    // Assert
    remove_file(&file).expect("the test's file goes");
    assert_eq!(written, Ok(()));
    assert_eq!(text, Ok(Some(String::from("{}\n"))));
}
