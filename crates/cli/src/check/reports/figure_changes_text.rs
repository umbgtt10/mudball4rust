// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::ratchet::figure_change::FigureChange;

// Figures that moved, one line each: its scope, then the figure before and
// after, behind what the move means.
pub struct FigureChangesText<'a> {
    prefix: &'a str,
    changes: &'a [FigureChange],
}

impl<'a> FigureChangesText<'a> {
    pub fn new(prefix: &'a str, changes: &'a [FigureChange]) -> Self {
        Self { prefix, changes }
    }

    pub fn text(&self) -> String {
        self.changes
            .iter()
            .map(|change| {
                format!(
                    "{}{}: weighted NCCD {:.4} -> {:.4}\n",
                    self.prefix, change.scope, change.recorded, change.current
                )
            })
            .collect()
    }
}
