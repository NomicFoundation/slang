# AGENTS.md

## Project Overview

Slang is a modular Solidity compiler tooling suite built by the Nomic Foundation. It provides a full-fidelity concrete syntax tree (CST) parser, semantic analysis, and binding computation for Solidity source code. It is **not** a replacement for solc — it focuses on code analysis and developer tooling, not bytecode generation.

- **Language**: Rust workspace with TypeScript/npm bindings via WASM
- **Supports**: Solidity versions 0.4.11 to latest 0.9.+
- **Published as**: `slang_solidity` (crates.io), `@nomicfoundation/slang` (npm)

Additionally, the repository also contains the crates for the under-development Slang v2, which for now is written in Rust (no TypeScript) and supports only versions starting from 0.8.0. The v2 implementation is a complete rewrite of the v1 codebase, with a new LALRPOP-based parser and redesigned architecture. Both v1 and v2 live in the same branch, in adjacent crates/packages.

## Repository Architecture

```tree
.                       (repo root)
├── bin/                Hermit-managed toolchain binaries (`cargo`, `node`, `npm`, `task`, ...)
├── scripts/            Shell entry points, incl. `bin/infra` (the infra CLI)
├── documentation/      MkDocs documentation site
└── crates/
    ├── infra/              Build tooling and the infra CLI
    ├── codegen/            Code generation from language definitions (v1)
    ├── codegen-v2/         Next-gen code generation (LALRPOP-based)
    ├── language/           Language definition building blocks (v1)
    ├── language-v2/        v2 language definitions
    ├── metaslang/
    │   ├── cst/            Generic CST library (build, navigate, query)
    │   ├── bindings/       Semantic binding computation
    │   ├── graph_builder/  Binding graph construction
    │   └── stack_graphs/   Stack graphs for scope analysis
    ├── solidity/
    │   ├── inputs/language/
    │   │   └── src/definition.rs   Grammar definition (hand-written v1 parser)
    │   ├── outputs/
    │   │   ├── cargo/crate/    Main published Rust crate (slang_solidity)
    │   │   ├── cargo/cli/      CLI tool (slang_solidity_cli)
    │   │   ├── cargo/wasm/     WASM bindings
    │   │   ├── cargo/tests/    Integration tests
    │   │   ├── npm/package/    npm package (@nomicfoundation/slang)
    │   │   └── spec/           Language specification generator
    │   └── testing/            Snapshots, perf, solc compat, sourcify tests
    └── solidity-v2/
        ├── inputs/language/
        │   └── src/definition.rs   Grammar definition (LALRPOP-based v2 parser)
        ├── outputs/
        │   └── cargo/
        │       ├── common/         Versions, EVM targets, diagnostics (slang_solidity_v2_common)
        │       ├── cst/            CST node types (slang_solidity_v2_cst)
        │       ├── parser/         LALRPOP-generated parser (slang_solidity_v2_parser)
        │       ├── ir/             CST lowered into the IR analysis runs on (slang_solidity_v2_ir)
        │       ├── semantic/       Binder, type system, analysis passes (slang_solidity_v2_semantic)
        │       ├── ast/            Public AST/type/ABI surface (slang_solidity_v2_ast)
        │       ├── slang_solidity/ Public API: `CompilationUnit` (slang_solidity_v2)
        │       └── tests/          Snapshot test runners (V2 integration tests)
        └── testing/
            ├── snapshots/          Golden files: cst_output/, binder_output/, diagnostics_output/
            ├── solc/               solc comparison suite (results.generated.json)
            └── utils/              Test utilities and V1 comparison tooling
```

v1 and v2 implementations coexist in the same `main` branch.

## Hermit/Toolchain Binaries

**Always use Hermit-managed binaries from `./bin/`** instead of system `PATH` versions. This ensures correct, reproducible tool versions:

```sh
./bin/cargo check --workspace # NOT: cargo check --workspace
./bin/npm install             # NOT: npm install
```

Available binaries in `./bin/`: `cargo`, `node`, `npm`, `npx`, `pnpm`, `gh`, `python3`, `pip`, `task`, and more.

**Don't run tests or linters/formatters directly**, but always use `./bin/task test` and `./bin/task lint` to ensure consistent configuration and versions.

## Task Runner

Setup, checking, testing, and linting are orchestrated by [Task](https://taskfile.dev), a task runner installed through Hermit like any other tool, so `task` is available on the `$PATH` of an activated environment (or as `$REPO_ROOT/bin/task`). Start with `task --list` to see what is available.

### Infra CLI

The `infra_cli` crate covers publishing and benchmarks. You can access its commands (from the hermit environment) by just running the `infra` script, which just refers to `$REPO_ROOT/scripts/bin/infra`. Start with `infra --help` to see what is available.

Note: Repository is actively migrating from `infra` to `task`. `infra_cli` will be deleted afterwards.

## Parallelism (v2)

`CompilationUnit::create()` parses source files and builds the IR in parallel over `rayon`'s ambient
thread pool (the caller's installed pool, or the global one otherwise); import resolution and
semantic analysis are still sequential. Fewer
than two sources skip `rayon` altogether and run on the calling thread, where the scheduling
overhead isn't worth it. There is no knob on the `Configuration` to opt out: to bound or serialize
the work, call `create()` inside `rayon::ThreadPool::install` on a pool of your own. One invariant
holds it together: **the compilation's results must not depend on the concurrency choice.**

Node ids are what make that hold. `ir::NodeIdGroups` partitions the id space into equally
sized, disjoint groups, and is the only way to get an `ir::NodeIdGenerator`: iterating it hands out
one generator per group.

`crates/solidity-v2/outputs/cargo/slang_solidity/src/tests/thread_safety.rs` guards this, both
across pool sizes and across concurrent builds.

## Code Generation

Many source files are auto-generated, and are either under a `/generated/` directory, or have `*.generated.*` in their name.

**Never edit these files directly.** Instead, modify the source definitions and regenerate using:

```sh
./bin/task check:codegen
```

Most of the generated files are produced from an accompanying `.jinja2` template next to them.
Despite the `.jinja2` file extension, they use [Tera](https://keats.github.io/tera/) v2 syntax — **not** Jinja2.

Templates whose name starts with `_` are never rendered on their own: they define shared
[components](https://keats.github.io/tera/#components).

## Sync Markers

The codebase uses `__MARKER_NAME__` inline comment tags to flag values that must be kept in sync across multiple files.
Whenever you see this annotation, it means all occurrences of that marker must be updated together.

**When touching any marked value**, find all files that share the same marker and update them together:

```sh
grep -r "__MARKER_NAME__" .
```

## Renovate Config

When editing `renovate.json` (or any `Cargo.toml` line paired with its custom regex manager via a [sync marker](#sync-markers)), validate locally before pushing, with the Renovate version CI pins:

- **Pinned version:** `export RENOVATE_VERSION=$(sed -n 's/.*RENOVATE_VERSION: "\(.*\)"/\1/p' .github/workflows/ci.yml)`
- **Schema check:** `npx --yes --package "renovate@$RENOVATE_VERSION" -- renovate-config-validator renovate.json`
- **Full extraction dry-run:** `LOG_LEVEL=debug npx --yes "renovate@$RENOVATE_VERSION" --platform=local --dry-run=full` — confirms each dep shows the expected `skipReason` / `updates`. Catches gotchas like `matchPackageNames` failing to match git-source cargo deps (where `packageName` is the git URL, not the `Cargo.toml` key — use `matchDepNames` for those).

## Snapshot Tests

For testing, we maintain snapshots checked into the repo:

- V1 Snapshots:
    - Parser: `crates/solidity/testing/snapshots/cst_output/`
    - Binder: `crates/solidity/testing/snapshots/bindings_output/`
- V2 Snapshots:
    - Parser: `crates/solidity-v2/testing/snapshots/cst_output/`
    - Binder: `crates/solidity-v2/testing/snapshots/binder_output/`
    - Diagnostics: `crates/solidity-v2/testing/snapshots/diagnostics_output/`
    - solc semantic tests: `crates/solidity-v2/testing/solc/results.generated.json`

When source changes cause snapshot mismatches, the test output shows the diff.
Simply re-run the tests, and they will update the snapshot files on disk automatically.
Then commit the updated snapshots alongside your code change.

### V2 Snapshot `.tests.config.json`

V2 test runner resolves a per-test `.tests.config.json`, by visiting the
file next to the test's `input.sol` and then in each parent directory, up
to the owning crate root.

Every field is optional and resolved independently, with the closest
config file providing it winning — so a nested config only needs to
override the individual fields it cares about.

- `override_language_versions`: when unset, it runs all language versions:

    ```json
    {
        "override_language_versions": {
            "specifier": { "type": "From", "from": "0.8.1" },
            "reason": "Explain why the other versions cannot run this..."
        }
    }
    ```

- `override_evm_target`: when unset, it uses the `solc` default target for each version:

    ```json
    {
        "override_evm_target": {
            "value": "Paris",
            "reason": "Explain why the target is pinned..."
        }
    }
    ```

- `expected_solc_divergence`: when unset: expects that both `slang` and `solc`
  result in the same outcome (success/warning/failure) for all versions. It can
  contain multiple non-overlapping entries:

    ```json
    {
        "expected_solc_divergence": [
            {
                "specifier": { "type": "Till", "till": "0.8.4" },
                "reason": "Explain why slang and solc are expected to disagree..."
            }
        ]
    }
    ```

## Diagnostics

### Messages

- A message puts source text and names in single quotes.
- A message is one sentence saying what is wrong with the source, not what Slang does.

### Structure

- A field of a diagnostic never holds Slang's wording.
- A field holding one of a fixed set of kinds or spellings is an enum.
- A diagnostic has a field only for what its message needs.

### Comments

- A comment on a check states the rule of Solidity it enforces.
- No Rust comment names solc, except to explain code that looks unexpected only because it matches
  solc. Agreement with solc is pinned by a diagnostics snapshot test instead.

### Missing checks

- A missing check is marked `TODO(validation) SDR[n]`, where `n` is the
  `slang-diagnostics-research` issue it waits on, or `SDR[n,m]` for several.
- The change that closes an issue removes it from every marker and deletes any marker left empty.
- A change's description links each issue it works on by URL, after `Closes` when the change
  closes it and `Part of` when it does not.

### Tests

- A change to a diagnostic has a diagnostics snapshot test for each of:
    - every case the check distinguishes
    - the accepted input nearest to a rejected one
    - each numeric boundary of the check: the value at it, one below and one above
    - each language version and EVM target that adds or removes the construct, and the supported
      one before it
    - a node to which another diagnostic also applies
- Every diagnostic in a snapshot, from Slang or solc, comes from the construct under test.
- The reason of an `expected_solc_divergence` says what solc does and why Slang differs.

## Important Gotchas

- **Asking for help/more info**: If you need more context or have questions, use the `AskUserQuestion` tool to ask the user for clarification. Don't guess or make assumptions about project details.
- **Commit messages**: Unless instructed otherwise, use a short, concise title. No verbose description, and no information about the AI chat session or original prompt.
- **Keep `AGENTS.md` up to date**: If you learn new important information about the project, or if you notice any of the above information is outdated, please update this file with the new details. This is the single source of truth for all agents working on this project.
