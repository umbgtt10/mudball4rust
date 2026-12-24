// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::findings_text::FindingsText;

fn link(from: &str, to: &str, kind: DependencyKind) -> Link {
    Link {
        from: String::from(from),
        to: String::from(to),
        kind,
    }
}

#[test]
fn text_of_each_kind_of_offence_names_its_scope_folder_and_links() {
    // Arrange
    let findings = [
        Finding {
            scope: String::from("node"),
            offence: Offence::ParentImport {
                folder: String::from("ibft"),
                link: link("ibft/parts/piece.rs", "ibft/hub.rs", DependencyKind::Import),
            },
        },
        Finding {
            scope: String::from("workspace"),
            offence: Offence::EnclosingCrate {
                folder: String::from("deployments"),
                link: link("deployments/sim", "deployments", DependencyKind::Normal),
            },
        },
        Finding {
            scope: String::from("workspace"),
            offence: Offence::FolderLoop {
                folder: String::new(),
                entries: vec![String::from("left"), String::from("right")],
                links: vec![
                    link("left/a", "right/b", DependencyKind::Normal),
                    link("right/c", "left/d", DependencyKind::Dev),
                ],
            },
        },
    ];

    // Act
    let text = FindingsText::new(&findings).text();

    // Assert
    assert_eq!(
        text,
        concat!(
            "node: parent import in ibft/: ibft/parts/piece.rs -> ibft/hub.rs\n",
            "workspace: enclosing crate in deployments/: deployments/sim -> deployments (normal)\n",
            "workspace: folder loop in ./ between left, right: left/a -> right/b (normal); right/c -> left/d (dev)\n",
            "mudball4rust: 3 offences\n",
        )
    );
}

#[test]
fn text_of_no_finding_says_so() {
    // Arrange
    let findings = [];

    // Act
    let text = FindingsText::new(&findings).text();

    // Assert
    assert_eq!(text, "mudball4rust: no offence\n");
}

#[test]
fn text_of_one_offence_counts_it_alone() {
    // Arrange
    let findings = [Finding {
        scope: String::from("workspace"),
        offence: Offence::EnclosingCrate {
            folder: String::from("tools"),
            link: link("tools/gen", "tools", DependencyKind::Build),
        },
    }];

    // Act
    let text = FindingsText::new(&findings).text();

    // Assert
    assert_eq!(
        text,
        concat!(
            "workspace: enclosing crate in tools/: tools/gen -> tools (build)\n",
            "mudball4rust: 1 offence\n",
        )
    );
}
