// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::workspace::member::Member;
use crate::workspace::member_dependency::MemberDependency;
use crate::workspace::workspace_layout::WorkspaceLayout;
use mudball4rust::graph::dependency_kind::DependencyKind;
use serde_json::Value;
use serde_json::from_str;
use std::path::Path;
use std::path::PathBuf;

const BINARY: &str = "bin";
const LIBRARIES: [&str; 6] = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];

// A workspace's layout from cargo's metadata: each member's folder from its
// manifest, its source folder from its library, else its binary, and its
// dependencies of every kind.
pub struct LayoutReading {
    json: String,
}

impl LayoutReading {
    pub fn new(json: String) -> Self {
        Self { json }
    }

    pub fn layout(&self) -> Result<WorkspaceLayout, RunFailure> {
        let metadata: Value = from_str(&self.json).map_err(|error| RunFailure::Metadata {
            reason: error.to_string(),
        })?;
        let root = PathBuf::from(metadata["workspace_root"].as_str().unwrap_or_default());
        let members = Self::list(&metadata["packages"])
            .iter()
            .map(|package| Member {
                name: String::from(package["name"].as_str().unwrap_or_default()),
                folder: Self::below(&root, &package["manifest_path"]),
                source: Self::source(&root, package),
                dependencies: Self::list(&package["dependencies"])
                    .iter()
                    .map(|dependency| MemberDependency {
                        name: String::from(dependency["name"].as_str().unwrap_or_default()),
                        kind: match dependency["kind"].as_str() {
                            Some("dev") => DependencyKind::Dev,
                            Some("build") => DependencyKind::Build,
                            _ => DependencyKind::Normal,
                        },
                    })
                    .collect(),
            })
            .collect();
        Ok(WorkspaceLayout { root, members })
    }

    fn below(root: &Path, file: &Value) -> String {
        let folder = Path::new(file.as_str().unwrap_or_default())
            .parent()
            .unwrap_or(root);
        let relative = folder.strip_prefix(root).unwrap_or(folder);
        let segments: Vec<String> = relative
            .components()
            .map(|component| component.as_os_str().to_string_lossy().into_owned())
            .collect();
        segments.join("/")
    }

    fn list(value: &Value) -> Vec<Value> {
        value.as_array().cloned().unwrap_or_default()
    }

    fn source(root: &Path, package: &Value) -> Option<String> {
        let targets = Self::list(&package["targets"]);
        let kinds = |target: &Value| -> Vec<String> {
            Self::list(&target["kind"])
                .iter()
                .map(|kind| String::from(kind.as_str().unwrap_or_default()))
                .collect()
        };
        let library = targets.iter().find(|target| {
            kinds(target)
                .iter()
                .any(|kind| LIBRARIES.contains(&kind.as_str()))
        });
        let binary = targets
            .iter()
            .find(|target| kinds(target).iter().any(|kind| kind == BINARY));
        library
            .or(binary)
            .map(|target| Self::below(root, &target["src_path"]))
    }
}
