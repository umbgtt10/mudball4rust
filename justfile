# Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
# SPDX-License-Identifier: MIT

# just looks for a POSIX `sh` on Windows and there is not reliably one on PATH;
# PowerShell is the one shell guaranteed present. Only recipe bodies are
# shell-interpreted, so this affects Windows alone.
set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

export RUSTFLAGS := "-D warnings"

# CI fails on drift instead of silently rewriting files nobody is there to
# review; a local run still formats in place.
fmt_mode := if env('CI', '') != '' { '--check' } else { '' }

default:
    @just --list

# Every commit message carries the two crates' grip and braintax, written in by
# .githooks/commit-msg. Git runs a repository's own hooks only where a clone
# asks it to: run this once a clone, on each machine.
hooks:
    git config core.hooksPath .githooks

# Formatting, clippy and tests -- cargo built-ins only, so it works on a fresh
# checkout with none of the house tools installed.
stage1:
    cargo fmt {{fmt_mode}}
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

# House rules, dependencies used, the dependency DAG, the technology-free core,
# duplication, CRAP, coverage, mirrored tests, file risk and the dependencies'
# advisories, in that order: see xtask/src/main.rs.
stage2:
    cargo xtask stage2
