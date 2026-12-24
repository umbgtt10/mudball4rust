// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::reading::crate_read::CrateRead;
use crate::reading::crate_sources::CrateSources;
use crate::reading::file_uses::FileUses;
use crate::reading::module_map::ModuleMap;
use crate::reading::source_file::SourceFile;
use crate::reading::source_text::SourceText;
use crate::workspace::layout_reading::LayoutReading;
use crate::workspace::member::Member;
use crate::workspace::metadata_source::MetadataSource;
use crate::workspace::source_tree::SourceTree;
use crate::workspace::workspace_read::WorkspaceRead;
use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use std::collections::BTreeSet;
use std::path::Path;

// A workspace read from its metadata and its source: the members not
// excluded, each crate's files read, and the dependencies between members of
// every kind, once each. A pattern excludes a member whose folder, or a file
// whose path below the root, contains it.
pub struct WorkspaceReader {
    metadata: Box<dyn MetadataSource>,
    tree: Box<dyn SourceTree>,
}

impl WorkspaceReader {
    pub fn new(metadata: Box<dyn MetadataSource>, tree: Box<dyn SourceTree>) -> Self {
        Self { metadata, tree }
    }

    pub fn read(&self, manifest: &Path, excluded: &[String]) -> Result<WorkspaceRead, RunFailure> {
        let layout = LayoutReading::new(self.metadata.metadata(manifest)?).layout()?;
        let members: Vec<Member> = layout
            .members
            .into_iter()
            .filter(|member| !Self::excludes(excluded, &format!("{}/", member.folder)))
            .collect();
        let reads = members
            .iter()
            .map(|member| self.crate_read(&layout.root, member, excluded))
            .collect::<Result<Vec<CrateRead>, RunFailure>>()?;
        let names: Vec<String> = members.iter().map(|member| member.name.clone()).collect();
        let named = &names;
        let dependencies: BTreeSet<Dependency> = members
            .iter()
            .enumerate()
            .flat_map(|(from, member)| {
                member.dependencies.iter().filter_map(move |declared| {
                    named
                        .iter()
                        .position(|name| *name == declared.name)
                        .filter(|to| *to != from)
                        .map(|to| Dependency {
                            from,
                            to,
                            kind: declared.kind,
                        })
                })
            })
            .collect();
        Ok(WorkspaceRead {
            crates: DependencyGraph {
                nodes: members.iter().map(|member| member.folder.clone()).collect(),
                weights: reads
                    .iter()
                    .map(|read| read.graph.weights.iter().sum())
                    .collect(),
                dependencies: dependencies.into_iter().collect(),
            },
            root: layout.root.display().to_string(),
            names,
            sources: members
                .iter()
                .map(|member| member.source.clone().unwrap_or_default())
                .collect(),
            counts: reads.iter().map(|read| read.counts).collect(),
            files: reads.into_iter().map(|read| read.graph).collect(),
        })
    }

    pub fn uses(
        &self,
        workspace: &WorkspaceRead,
        member: usize,
        node: &str,
    ) -> Result<FileUses, RunFailure> {
        let source = &workspace.sources[member];
        let text = self
            .tree
            .read(&Path::new(&workspace.root).join(source).join(node))?;
        let map = ModuleMap::new(&workspace.files[member].nodes);
        let source_file = SourceFile::parse(&format!("{source}/{node}"), &text)?;
        Ok(source_file.uses(&map.module_of(node), &map))
    }

    fn crate_read(
        &self,
        root: &Path,
        member: &Member,
        excluded: &[String],
    ) -> Result<CrateRead, RunFailure> {
        let Some(source) = &member.source else {
            return Ok(CrateRead {
                graph: DependencyGraph {
                    nodes: Vec::new(),
                    weights: Vec::new(),
                    dependencies: Vec::new(),
                },
                counts: TypeCount {
                    traits: 0,
                    types: 0,
                },
            });
        };
        let folder = root.join(source);
        let files = self
            .tree
            .files(&folder)?
            .into_iter()
            .filter(|file| !Self::excludes(excluded, &format!("{source}/{file}")))
            .map(|path| {
                let text = self.tree.read(&folder.join(&path))?;
                Ok(SourceText { path, text })
            })
            .collect::<Result<Vec<SourceText>, RunFailure>>()?;
        CrateSources::new(source.clone(), files).read()
    }

    fn excludes(excluded: &[String], path: &str) -> bool {
        excluded
            .iter()
            .any(|pattern| path.contains(pattern.as_str()))
    }
}
