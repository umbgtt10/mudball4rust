// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;

// Offences as text, one line each after a prefix, with the links that make
// it.
pub struct FindingsText<'a> {
    prefix: &'a str,
    findings: &'a [Finding],
}

impl<'a> FindingsText<'a> {
    pub fn new(prefix: &'a str, findings: &'a [Finding]) -> Self {
        Self { prefix, findings }
    }

    pub fn text(&self) -> String {
        self.findings
            .iter()
            .map(|finding| {
                format!(
                    "{}{}: {}\n",
                    self.prefix,
                    finding.scope,
                    Self::offence(&finding.offence)
                )
            })
            .collect()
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
