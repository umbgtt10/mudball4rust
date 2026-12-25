// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serge4rust::crap::crap_report_parser::CrapReportParser;
use serge4rust::gates::boundary::boundary_rule::BoundaryRule;
use serge4rust::gates::boundary::crate_root_attributes::CrateRootAttributes;
use serge4rust::gates::boundary::disk_source_files::DiskSourceFiles;
use serge4rust::gates::boundary::package_dependencies::PackageDependencies;
use serge4rust::gates::boundary_gate::BoundaryGate;
use serge4rust::gates::coverage_gate::CoverageGate;
use serge4rust::gates::crap_gate::CrapGate;
use serge4rust::gates::deny_gate::DenyGate;
use serge4rust::gates::dry_gate::DryGate;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::grout_gate::GroutGate;
use serge4rust::gates::iceberg_gate::IcebergGate;
use serge4rust::gates::mudball_gate::MudballGate;
use serge4rust::gates::octopus_gate::OctopusGate;
use serge4rust::gates::shear_gate::ShearGate;
use serge4rust::gates::shuck_gate::ShuckGate;
use serge4rust::gates::stage::Stage;
use serge4rust::gates::stern_gate::SternGate;
use serge4rust::gates::twin_gate::TwinGate;
use serge4rust::process::system_command_runner::SystemCommandRunner;
use serge4rust::scores::hook_failure::HookFailure;
use serge4rust::scores::scoring_hook::ScoringHook;
use std::env::args;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

const CLI_PACKAGE: &str = "cargo-mudball4rust";
const CORE_DIRECTORY: &str = "core";
const CORE_PACKAGE: &str = "mudball4rust-core";
const CRAP_THRESHOLD: &str = "15";
const CRATES_DIRECTORY: &str = "crates";
const CLI_DIRECTORY: &str = "cli";
const DENY_FETCH_ATTEMPTS: usize = 3;
const DRY_BASELINE: &str = "dry4rust-baseline.json";
const DRY_MIN_NODES: &str = "25";
const ICEBERG_THRESHOLD: &str = "5";
const VALIDATION_PACKAGE: &str = "validation";
const XTASK_PACKAGE: &str = "xtask";

// Reading the real process argv and wiring the concrete runner are the two
// things no test can reach, so they are all this binary does.
fn main() -> ExitCode {
    match args().nth(1).as_deref() {
        Some("stage2") => run_stage2(),
        Some("grip-braintax") => match grip_braintax() {
            Ok(()) => ExitCode::SUCCESS,
            Err(reason) => {
                eprintln!("grip-braintax: {reason}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo xtask <stage2|grip-braintax>");
            ExitCode::FAILURE
        }
    }
}

// The two published crates, crates/core and crates/cli, scored as staged, for
// the commit-msg hook in .githooks/: given the message's file, the scores are
// written into it, above its trailers; given none, they are printed.
fn grip_braintax() -> Result<(), HookFailure> {
    let runner = SystemCommandRunner::new();
    ScoringHook::new(
        &runner,
        String::from(CRATES_DIRECTORY),
        vec![String::from(CORE_DIRECTORY), String::from(CLI_DIRECTORY)],
    )
    .run(args().nth(2))
}

fn run_stage2() -> ExitCode {
    let root = workspace_root();
    let manifest_path = root.join("Cargo.toml").to_string_lossy().into_owned();
    let runner = SystemCommandRunner::new();
    let parser = CrapReportParser::new();

    // The house rules over every package, xtask and the validation included:
    // stern4rust's shape and style first -- its corrections are renames and
    // moves -- then grout4rust's design and shuck4rust's tests.
    let every_package = vec![
        String::from(CORE_PACKAGE),
        String::from(CLI_PACKAGE),
        String::from(VALIDATION_PACKAGE),
        String::from(XTASK_PACKAGE),
    ];
    let stern = SternGate::new(&runner, manifest_path.clone(), every_package.clone());
    let grout = GroutGate::new(&runner, manifest_path.clone(), every_package.clone());
    let shuck = ShuckGate::new(&runner, manifest_path.clone(), every_package);

    // Every declared dependency used, in the section that uses it.
    let shear = ShearGate::new(&runner, manifest_path.clone());
    // Then the octopus structs, every member: no struct holding injected
    // collaborators writes two of them on one path in more methods, or tangles
    // them more, than the defaults or octopus4rust-baseline.json allow. Before
    // mudball4rust, for stern4rust's reason: its corrections move methods and
    // create files, which the folder rule then measures.
    let octopus = OctopusGate::new(&runner, manifest_path.clone());
    // Then the dependency DAG: every import between a crate's files, and every
    // dependency between the workspace's crates, dev-dependencies included,
    // following the folder tree, against mudball4rust-baseline.json. After
    // cargo-shear, whose corrections drop dependencies it reads; before
    // dry4rust, for stern4rust's reason: its corrections move files.
    let mudball = MudballGate::new(&runner, manifest_path.clone());

    // The core free of technology: no_std, no unsafe code, no dependency, and
    // nothing a file there reaches that would print or touch the system.
    let sources = DiskSourceFiles::new();
    let dependencies = PackageDependencies::new();
    let attributes = CrateRootAttributes::new();
    let core_source = root.join(CRATES_DIRECTORY).join(CORE_DIRECTORY).join("src");
    let boundary = BoundaryGate::new(
        &runner,
        &sources,
        &dependencies,
        &attributes,
        manifest_path.clone(),
        BoundaryRule {
            package: String::from(CORE_PACKAGE),
            allowed_crates: Vec::new(),
            crate_root: core_source.join("lib.rs"),
            required_attributes: vec![String::from("no_std"), String::from("forbid(unsafe_code)")],
            source_dirs: vec![core_source],
            forbidden_modules: vec![String::from("std")],
            forbidden_macros: vec![
                String::from("dbg"),
                String::from("eprint"),
                String::from("eprintln"),
                String::from("print"),
                String::from("println"),
            ],
            forbidden_methods: Vec::new(),
        },
    );

    // Removing a duplicate moves code between files, which changes what the
    // gates behind it measure. The two crates' sources, what dry4rust.toml
    // leaves in, at the floor the *4rust tools use.
    let dry = DryGate::new(
        &runner,
        root.to_string_lossy().into_owned(),
        root.join(DRY_BASELINE).to_string_lossy().into_owned(),
        String::from(DRY_MIN_NODES),
    );

    // The published crates are what the bill is paid on.
    let published = vec![String::from(CORE_PACKAGE), String::from(CLI_PACKAGE)];
    let crap = CrapGate::new(
        &runner,
        &parser,
        manifest_path.clone(),
        published.clone(),
        String::from(CRAP_THRESHOLD),
    );
    let coverage = CoverageGate::reusing_build(
        &runner,
        manifest_path.clone(),
        published.clone(),
        None,
        String::from(CORE_PACKAGE),
        None,
    );
    let twin = TwinGate::new(&runner, manifest_path.clone(), published.clone());
    let iceberg = IcebergGate::new(
        &runner,
        manifest_path.clone(),
        published,
        String::from(ICEBERG_THRESHOLD),
    );
    // Last: its advisories change without the code changing.
    let deny = DenyGate::new(&runner, manifest_path, DENY_FETCH_ATTEMPTS);

    let gates: Vec<&dyn Gate> = vec![
        &stern, &grout, &shuck, &shear, &octopus, &mudball, &boundary, &dry, &crap, &coverage,
        &twin, &iceberg, &deny,
    ];

    match Stage::new(gates).run() {
        Ok(()) => {
            println!("\nmudball4rust Stage 2 passed!");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one directory below the workspace root")
        .to_path_buf()
}
