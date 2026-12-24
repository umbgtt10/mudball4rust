// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::path::MAIN_SEPARATOR;
use std::path::Path;
use std::path::PathBuf;

pub struct ShownPath {
    path: PathBuf,
}

impl ShownPath {
    pub fn new(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
        }
    }

    pub fn text(&self) -> String {
        self.path.display().to_string().replace(MAIN_SEPARATOR, "/")
    }
}
