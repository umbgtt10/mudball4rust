// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::what_if::proposed_edit::ProposedEdit;
use crate::command::invocation::Invocation;
use crate::failures::run_failure::RunFailure;
use std::path::PathBuf;

const CHECK: &str = "check";
const DEFAULT_MANIFEST: &str = "Cargo.toml";
const FLAG: &str = "--";
const JSON: &str = "--json";
const MANIFEST_PATH: &str = "--manifest-path";
const MERGE: &str = "--merge";
const MOVE: &str = "--move";
const NEEDS: [(&str, &str); 4] = [
    (MERGE, "--merge needs two files"),
    (MOVE, "--move needs a file and a folder"),
    (SPLIT, "--split needs a file and at least one function"),
    (WITHOUT, "--without needs two files"),
];
const SPLIT: &str = "--split";
const SUBCOMMAND: &str = "mudball4rust";
const WHAT_IF: &str = "what-if";
const WITHOUT: &str = "--without";
const WRITE_BASELINE: &str = "--write-baseline";

// The command line: the subcommand's name, `check` or `what-if`, the manifest,
// the report's form, the baseline's recording and the moves a what-if scores.
pub struct Arguments {
    words: Vec<String>,
}

impl Arguments {
    pub fn new(words: Vec<String>) -> Self {
        Self { words }
    }

    pub fn invocation(&self) -> Result<Invocation, RunFailure> {
        let mut invocation = Invocation {
            manifest: PathBuf::from(DEFAULT_MANIFEST),
            json: false,
            write_baseline: false,
            edits: Vec::new(),
        };
        let mut what_if = false;
        let mut at = 0;
        while let Some(word) = self.words.get(at) {
            at += 1;
            match word.as_str() {
                SUBCOMMAND | CHECK => {}
                WHAT_IF => what_if = true,
                JSON => invocation.json = true,
                WRITE_BASELINE => invocation.write_baseline = true,
                MANIFEST_PATH => {
                    let path = self.words.get(at).ok_or_else(|| RunFailure::Arguments {
                        reason: format!("{MANIFEST_PATH} needs the path of a manifest"),
                    })?;
                    at += 1;
                    invocation.manifest = PathBuf::from(path);
                }
                WITHOUT | MOVE | MERGE | SPLIT => {
                    let (edit, taken) = self.edit(word, at)?;
                    at += taken;
                    invocation.edits.push(edit);
                }
                other => {
                    return Err(RunFailure::Arguments {
                        reason: format!("unknown argument {other}"),
                    });
                }
            }
        }
        Self::checked(invocation, what_if)
    }

    fn checked(invocation: Invocation, what_if: bool) -> Result<Invocation, RunFailure> {
        let refused = |reason: String| Err(RunFailure::Arguments { reason });
        match (what_if, invocation.edits.first(), invocation.write_baseline) {
            (true, None, _) => refused(format!(
                "{WHAT_IF} needs an edit: {WITHOUT}, {MOVE}, {MERGE} or {SPLIT}"
            )),
            (true, Some(_), true) => refused(format!("{WHAT_IF} never writes the baseline")),
            (false, Some(edit), _) => refused(format!("{} belongs to {WHAT_IF}", Self::flag(edit))),
            _ => Ok(invocation),
        }
    }

    fn edit(&self, flag: &str, at: usize) -> Result<(ProposedEdit, usize), RunFailure> {
        let operands: Vec<String> = self.words[at..]
            .iter()
            .take_while(|word| !word.starts_with(FLAG))
            .cloned()
            .collect();
        match (flag, operands.as_slice()) {
            (WITHOUT, [from, to, ..]) => Ok((
                ProposedEdit::Without {
                    from: from.clone(),
                    to: to.clone(),
                },
                2,
            )),
            (MOVE, [file, folder, ..]) => Ok((
                ProposedEdit::Move {
                    file: file.clone(),
                    folder: folder.clone(),
                },
                2,
            )),
            (MERGE, [kept, gone, ..]) => Ok((
                ProposedEdit::Merge {
                    kept: kept.clone(),
                    gone: gone.clone(),
                },
                2,
            )),
            (SPLIT, [file, functions @ ..]) if !functions.is_empty() => Ok((
                ProposedEdit::Split {
                    file: file.clone(),
                    functions: functions.to_vec(),
                },
                operands.len(),
            )),
            _ => Err(RunFailure::Arguments {
                reason: NEEDS
                    .iter()
                    .find(|(needing, _)| *needing == flag)
                    .map_or(String::new(), |(_, reason)| String::from(*reason)),
            }),
        }
    }

    fn flag(edit: &ProposedEdit) -> &'static str {
        match edit {
            ProposedEdit::Without { .. } => WITHOUT,
            ProposedEdit::Move { .. } => MOVE,
            ProposedEdit::Merge { .. } => MERGE,
            ProposedEdit::Split { .. } => SPLIT,
        }
    }
}
