# ADR-EntanglementAsARatchet

## Status

- **Status:** Proposed
- **Date:** 2026-12-23

## Context

The owner's notes ask that the dependency graph be measured, so that its shape can be tracked across commits as the
grip/braintax ratio is. The candidates: NCCD (Lakos), propagation cost (MacCormack, Rusnak and Baldwin), and Martin's
instability, abstractness and distance.

## Decision

Each crate's NCCD is gated as a ratchet against its recorded figure: a change may lower it, never raise it.
Propagation cost and Martin's metrics are reported, not gated.

## Forcing constraints / Evidence

- **NCCD is size-aware and separates what matters.** Measured: the platform's crates at or below 1.1; protocol A's
  node crate 2.96 (3.56 before its last restructuring), its in-memory deployment 2.29, its recovery 1.85.
- **Propagation cost punishes small crates:** reach over the square of the size, so a 2-module crate scores 0.75 and
  a per-crate ceiling would fire on the tiniest crates first.
- **Martin's metrics degenerate under one object per file:** a file is a trait or not, so abstractness is 0 or 1. Per
  crate, distance flags the types crates as stable and concrete, which is right for a crate of records.
- **A ratchet needs no threshold:** dry4rust's and stingy4rust's baselines already work this way, and nobody knows
  where an absolute NCCD ceiling should sit.

## Rejected alternatives

- **An absolute NCCD or propagation-cost ceiling per crate:** a number with no ground, firing on small crates.
- **Martin's distance as a gate:** it refuses record crates for being what they should be.
