// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Why the fixture could not be read or the subcommand not run over it.
#[derive(Debug)]
pub enum FixtureFailure {
    Launch { reason: String },
    Refused { stderr: String },
    Unreadable { reason: String },
}
