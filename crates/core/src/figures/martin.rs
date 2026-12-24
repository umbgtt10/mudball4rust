// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Robert Martin's figures of one crate: instability, efferent over all its
// coupling; abstractness, its traits over all its types; and the distance from
// the main sequence, |abstractness + instability - 1|.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Martin {
    pub instability: f64,
    pub abstractness: f64,
    pub distance: f64,
}
