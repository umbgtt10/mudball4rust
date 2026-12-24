// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;

// The offences as text, one line each with the links that make it, then how
// many there are.
pub struct FindingsText<'a> {
    findings: &'a [Finding],
}

impl<'a> FindingsText<'a> {
    pub fn new(findings: &'a [Finding]) -> Self {
        Self { findings }
    }

    pub fn text(&self) -> String {
        let lines: String = self
            .findings
            .iter()
            .map(|finding| format!("{}: {}\n", finding.scope, Self::offence(&finding.offence)))
            .collect();
        let total = match self.findings.len() {
            0 => String::from("no offence"),
            1 => String::from("1 offence"),
            count => format!("{count} offences"),
        };
        format!("{lines}mudball4rust: {total}\n")
    }

    fn link(link: &Link) -> String {
        let kind = match link.kind {
            DependencyKind::Import => "",
            DependencyKind::Normal => " (normal)",
            DependencyKind::Build => " (build)",
            DependencyKind::Dev => " (dev)",
        };
        format!("{} -> {}{kind}", link.from, link.to)
    }

    fn offence(offence: &Offence) -> String {
        let shown = |folder: &str| match folder.is_empty() {
            true => String::from("./"),
            false => format!("{folder}/"),
        };
        match offence {
            Offence::ParentImport { folder, link } => {
                format!("parent import in {}: {}", shown(folder), Self::link(link))
            }
            Offence::EnclosingCrate { folder, link } => {
                format!("enclosing crate in {}: {}", shown(folder), Self::link(link))
            }
            Offence::FolderLoop {
                folder,
                entries,
                links,
            } => format!(
                "folder loop in {} between {}: {}",
                shown(folder),
                entries.join(", "),
                links
                    .iter()
                    .map(Self::link)
                    .collect::<Vec<String>>()
                    .join("; ")
            ),
        }
    }
}
