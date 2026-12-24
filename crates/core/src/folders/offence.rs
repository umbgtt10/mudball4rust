// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::link::Link;
use alloc::string::String;
use alloc::vec::Vec;

// What the folder rule refuses: a subfolder importing its folder's own file; a
// crate depending on the crate whose folder holds it; a folder's entries
// depending on one another in a loop, with the dependencies that make it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Offence {
    ParentImport {
        folder: String,
        link: Link,
    },
    EnclosingCrate {
        folder: String,
        link: Link,
    },
    FolderLoop {
        folder: String,
        entries: Vec<String>,
        links: Vec<Link>,
    },
}
