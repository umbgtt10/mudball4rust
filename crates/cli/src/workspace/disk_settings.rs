// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::workspace::settings_store::SettingsStore;
use crate::workspace::shown_path::ShownPath;
use std::fs::read_to_string;
use std::fs::write;
use std::io::ErrorKind;
use std::path::Path;

// The configuration and the baseline on disk; a file not there is absent.
pub struct DiskSettings;

impl SettingsStore for DiskSettings {
    fn text(&self, file: &Path) -> Result<Option<String>, RunFailure> {
        match read_to_string(file) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound && !file.exists() => Ok(None),
            Err(error) => Err(RunFailure::Unreadable {
                path: ShownPath::new(file).text(),
                reason: error.to_string(),
            }),
        }
    }

    fn write(&self, file: &Path, text: &str) -> Result<(), RunFailure> {
        write(file, text).map_err(|error| RunFailure::Unwritable {
            path: ShownPath::new(file).text(),
            reason: error.to_string(),
        })
    }
}
