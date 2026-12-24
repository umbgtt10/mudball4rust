// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Which graph the rule judges: a crate's files, whose folders hold files, or a
// workspace's crates, each crate a folder that may hold other crates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Files,
    Crates,
}
