// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::reports::figure_changes_text::FigureChangesText;
use crate::check::reports::findings_text::FindingsText;
use crate::check::what_if::what_if_result::WhatIfResult;
use mudball4rust::ratchet::figure_change::FigureChange;

const TOLERANCE: f64 = 1e-9;

// A move's result as lines: the figures it lowers and raises, the offences it
// removes and adds, then how many of each.
pub struct WhatIfText<'a> {
    result: &'a WhatIfResult,
}

impl<'a> WhatIfText<'a> {
    pub fn new(result: &'a WhatIfResult) -> Self {
        Self { result }
    }

    pub fn text(&self) -> String {
        let result = self.result;
        let (risen, fallen): (Vec<FigureChange>, Vec<FigureChange>) = result
            .figures
            .iter()
            .filter(|figure| (figure.after - figure.before).abs() > TOLERANCE)
            .map(|figure| FigureChange {
                scope: figure.scope.clone(),
                recorded: figure.before,
                current: figure.after,
            })
            .partition(|change| change.current > change.recorded);
        let moved = result.removed.len() + result.added.len() + risen.len() + fallen.len();
        match moved {
            0 => String::from("mudball4rust: what-if: nothing changes\n"),
            _ => [
                FigureChangesText::new("fallen: ", &fallen).text(),
                FigureChangesText::new("risen: ", &risen).text(),
                FindingsText::new("removed: ", &result.removed).text(),
                FindingsText::new("added: ", &result.added).text(),
                format!(
                    "mudball4rust: what-if: {} removed, {} added; {} fallen, {} risen\n",
                    result.removed.len(),
                    result.added.len(),
                    fallen.len(),
                    risen.len()
                ),
            ]
            .concat(),
        }
    }
}
