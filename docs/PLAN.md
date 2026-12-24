# mudball4rust -- plan

- **Status:** Slice 0 built (branch `slice-0`), awaiting the owner's merge; slice 1 next.
- **Date:** 2026-12-24
- **Design:** [`DESIGN.md`](DESIGN.md), decisions M1 to M10 settled by the owner on 2026-12-24.

Seven slices, each on a branch of its own, each gated on its own and merged by the owner. Every test is written first
and seen failing for the reason expected. The test names below follow the house's `<method>_<description>_<outcome>`;
each slice adds what its code needs beyond them, and none drops one without the owner's word.

## Slice 0 -- the gates, the hooks, CI and the fixture's skeleton

What every later slice is gated by, built before any of the tool.

- **`xtask/`**, on serge4rust 0.3: `cargo xtask stage2` runs stern4rust, grout4rust and shuck4rust over every package,
  cargo-shear, dry4rust against `dry4rust-baseline.json`, crap4rust and the coverage gate over `mudball4rust-core` and
  `cargo-mudball4rust`, twin4rust, iceberg4rust, a boundary gate holding the core to `no_std`,
  `forbid(unsafe_code)` and no dependency, and cargo-deny last. `cargo xtask grip-braintax` writes the scores of
  `core/` and `cli/` into a commit message.
- **`justfile`**: `hooks`, `stage1` (format, clippy over every target, the tests), `stage2`.
- **`.githooks/commit-msg`**: the scores in every commit message, from the commit that brings it.
- **The layout:** the two published crates under `crates/`, where serge4rust's scoring finds a library's crates.
- **CI** (`.github/workflows/ci.yml`): both stages on Linux, Windows and macOS.
- **Configuration:** `stern4rust.toml` (the header), `dry4rust.toml`, an empty `dry4rust-baseline.json`, `deny.toml`.
- **`fixture/`**, a workspace of its own outside this one, and **`validation/`**, the crate that runs the built
  subcommand over it. The skeleton holds the first case, a clean tree.

Tests (`validation/tests/`):

- `metadata_of_the_fixture_lists_every_case_member` -- the fixture is a workspace cargo reads, its members the cases.
- `run_over_the_fixture_before_the_tool_exists_fails` -- until slice 3 the subcommand checks nothing and says so, so
  no gate can take it for a pass.

And `crates/cli/tests/`: `main_before_the_tool_exists_fails_saying_it_checks_nothing`, which runs the built binary, so
the coverage gate measures its `main`.

## Slice 1 -- the core: the graph, the projection, the components, the levels

`mudball4rust-core`, `no_std`, over hand-built graphs; nothing read from disk.

- **`DependencyGraph`**: nodes, each a path of segments; dependencies, each from one node to another with its kind
  (an import at the file scale; normal, build or dev at the crate scale).
- **`FolderProjection`**: each dependency judged at the lowest folder holding both ends, between that folder's two
  entries, an own file or a subfolder.
- **`FolderRule`**: the verdicts of section 4 and 5 -- an own file importing a subfolder allowed; a subfolder
  importing its folder's own file refused (`ParentImport`); entries of one kind in a loop refused (`FolderLoop`); at
  the crate scale, a crate nested in another's folder depending on the enclosing crate refused (`EnclosingCrate`).
- **`StrongComponents`** (Tarjan): the loops of a graph, every member named.
- **`FolderLevels`**: each folder's entries in levels, its own files first.

Tests (`core/tests/`):

- `judge_of_an_own_file_importing_a_subfolder_is_allowed`
- `judge_of_a_subfolder_importing_its_parent_s_own_file_is_a_parent_import`
- `judge_of_a_file_deep_in_a_subfolder_importing_the_parent_s_file_is_judged_at_the_parent`
- `judge_of_two_subfolders_one_way_is_allowed`
- `judge_of_two_subfolders_both_ways_is_a_folder_loop_naming_both`
- `judge_of_two_folders_looping_with_no_two_files_looping_is_a_folder_loop`
- `judge_of_two_files_of_one_folder_both_ways_is_a_folder_loop`
- `judge_of_a_crate_depending_on_the_crate_enclosing_its_folder_is_an_enclosing_crate`
- `judge_of_a_dev_dependency_closing_a_loop_is_a_folder_loop`
- `components_of_a_tree_are_single_nodes`
- `components_of_a_loop_of_three_names_all_three`
- `levels_of_a_folder_put_its_own_files_first_and_each_entry_below_what_imports_it`

## Slice 2 -- the figures and the breakdown

- **`Nccd`**: CCD over the balanced binary tree of as many nodes, over nodes and weighted by functions (section 10,
  M10).
- **`PropagationCost`** and **`MartinFigures`** (instability, abstractness, distance), per crate, reported.
- **`Breakdown`** (section 13, M9): per node what it reaches, what reaches it, its functions and its share; per loop
  the dependencies closing it, ranked by the pairs each alone carries; per dependency the pairs lost if it went; the
  dependencies carrying none of their own.

Tests:

- `nccd_of_the_seven_node_shapes_orders_them_as_the_design_s_table` -- 0.41, 0.76, 1.00, 1.12, 1.65, and the chain
  with every shortcut at 1.65.
- `nccd_of_a_graph_with_one_more_dependency_is_never_lower`
- `weighted_nccd_of_two_files_merged_is_never_lower_than_before`
- `weighted_nccd_of_a_file_split_into_two_independent_halves_is_lower`
- `propagation_cost_of_two_modules_one_on_the_other_is_three_quarters`
- `breakdown_shares_of_every_node_add_up_to_the_ccd`
- `breakdown_of_a_dependency_another_path_repeats_carries_no_pair`
- `breakdown_of_a_loop_ranks_the_dependency_carrying_most_pairs_first`

## Slice 3 -- the shell: `cargo metadata` and the syn reader

`cargo-mudball4rust`: the members and their dependencies of every kind from `cargo metadata`; each member's `src/`
read with syn -- every `use crate::`, `super::` and `self::` line under every `cfg`, a glob import naming its module,
each target the longest prefix of its path that is a module file -- and each file's functions counted. Validated over
the fixture, which grows one case per row of the design's section 14.

Tests (`cli/tests/`, `validation/tests/`):

- `read_of_a_use_line_with_nested_braces_names_every_target_module`
- `read_of_a_use_line_naming_an_item_targets_the_item_s_module_file`
- `read_of_a_super_path_resolves_from_the_file_s_own_module`
- `read_of_an_import_behind_a_cfg_is_kept`
- `read_of_lib_rs_and_mod_rs_registers_modules_without_an_import`
- `count_of_a_file_s_functions_includes_methods_and_associated_functions`
- one validation test per fixture case: a clean tree passes; a subfolder importing its parent's file, a loop between
  two files, a loop between two folders with no loop between files, a loop behind a `cfg`, a glob import, a dev loop
  between two crates and two crate folders depending on each other with no crate loop are each refused, naming what
  makes them; two files whose merge lowers the figure over files but not the weighted one.

## Slice 4 -- configuration, baseline, reports, exit codes -- release 0.1.0

- **`mudball4rust.toml`**: the excluded paths.
- **`mudball4rust-baseline.json`**: offences and figures as section 13 lists them; `--write-baseline`.
- **Reports**, text and JSON, with the breakdown; exit codes 0, 2 and 1.

Tests:

- `check_against_a_baseline_holding_every_offence_exits_zero`
- `check_with_an_offence_the_baseline_does_not_hold_exits_two_naming_it`
- `check_with_a_loop_grown_beyond_its_recorded_members_exits_two`
- `check_with_a_weighted_nccd_above_its_recorded_figure_exits_two`
- `check_with_an_offence_gone_reports_it_stale_and_exits_zero`
- `check_of_a_workspace_that_does_not_build_its_metadata_exits_one`
- `report_as_json_names_every_file_by_its_path`

## Slice 5 -- the what-if -- release 0.2.0

`cargo mudball4rust what-if` over the graph edited in memory: `--without`, `--move`, `--merge`, `--split`.

Tests:

- `what_if_without_a_loop_s_closing_import_reports_the_loop_gone_and_the_lower_figure`
- `what_if_move_of_a_shared_file_below_both_users_clears_the_folder_loop`
- `what_if_merge_of_two_files_never_lowers_the_weighted_figure`
- `what_if_touches_no_file_of_the_workspace`

## Slice 6 -- the workspaces take it

The platform workspace brought to zero first, its baseline empty (M6); then protocols A and B baselined, each burned
down in batches of its own with no behaviour change, protocol A's largest loop and its fixtures crate first. After
0.1.0, each workspace's commit-msg hook writes its NCCDs beside grip and braintax (M8). Each workspace's changes are
that workspace's commits, under its own gates and rules.
