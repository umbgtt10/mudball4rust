// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::command::cli::Cli;
use std::env::args;
use std::env::var;
use std::process::ExitCode;

const FAILED: u8 = 1;

fn main() -> ExitCode {
    let cargo = var("CARGO").unwrap_or(String::from("cargo"));
    let outcome = Cli::new(args().skip(1).collect(), cargo).run();
    match outcome.code {
        FAILED => eprint!("{}", outcome.text),
        _ => print!("{}", outcome.text),
    }
    ExitCode::from(outcome.code)
}
