// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::entry::Entry;
use crate::folders::placement::Placement;
use crate::folders::scale::Scale;
use alloc::string::String;
use alloc::vec::Vec;

const OWN_CRATE: &str = ".";
const SEPARATOR: char = '/';

// Each dependency projected onto the lowest folder holding both ends. A file's
// folder is its path less its name; a crate's folder is its path, so a crate
// lies inside the folder of the crate enclosing it, as that folder's own entry.
pub struct FolderProjection {
    scale: Scale,
}

impl FolderProjection {
    pub fn new(scale: Scale) -> Self {
        Self { scale }
    }

    pub fn entry(&self, node: &str, folder: &str) -> Entry {
        let segments = Self::segments(node);
        let depth = Self::segments(folder).len();
        match self.scale {
            Scale::Files => Entry {
                name: String::from(segments[depth]),
                own: segments.len() == depth + 1,
            },
            Scale::Crates if segments.len() == depth => Entry {
                name: String::from(OWN_CRATE),
                own: true,
            },
            Scale::Crates => Entry {
                name: String::from(segments[depth]),
                own: false,
            },
        }
    }

    pub fn folders_of(&self, node: &str) -> Vec<String> {
        let held = self.held(node);
        (0..=held.len())
            .map(|depth| held[..depth].join("/"))
            .collect()
    }

    pub fn placement(&self, from: &str, to: &str) -> Placement {
        let (source, target) = (self.held(from), self.held(to));
        let shared = source
            .iter()
            .zip(target.iter())
            .take_while(|(left, right)| left == right)
            .count();
        let folder = source[..shared].join("/");
        Placement {
            from: self.entry(from, &folder),
            to: self.entry(to, &folder),
            folder,
        }
    }

    fn held<'n>(&self, node: &'n str) -> Vec<&'n str> {
        let segments = Self::segments(node);
        match self.scale {
            Scale::Files => segments[..segments.len() - 1].to_vec(),
            Scale::Crates => segments,
        }
    }

    fn segments(path: &str) -> Vec<&str> {
        path.split(SEPARATOR)
            .filter(|segment| !segment.is_empty())
            .collect()
    }
}
