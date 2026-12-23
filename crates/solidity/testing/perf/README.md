# Slang benchmarks

This folder contains different benchmarks that allow us to keep track of how Slang compares to other libraries, or how it compares to itself over time.

We have two crates, one for each supported platform:

## [`cargo`](./cargo/)

The cargo crate contains four benchmark entry points (plus a shared library), each serving its purpose:

- [`benches/comparison`](./cargo/benches/comparison/main.rs): Runs the parsing process in different libraries for a number of [projects], and track the number of cycles/instructions and memory consumption with callgrind.
- [`benches/slang`](./cargo/benches/slang/main.rs): Runs different processes, like parsing, binding, cursor, etc. for just a couple of [projects]. It also uses callgrind.
- [`benches/slang_v2`](./cargo/benches/slang_v2/main.rs): Runs everything a user of the public API pays for, split in [five phases](#the-slang_v2-phases) (`version_inference`, `parsing`, `semantic`, `queries`, and `teardown`), for just a couple of [projects]. It also uses callgrind.
- [`benches/slang_v2_wall_clock`](./cargo/benches/slang_v2_wall_clock/main.rs): Measures the v2 pipeline in [wall-clock time](#wall-clock-benchmarks) instead, using `divan`. This is the suite that can see parallelism.
- [`src/lib.rs`](./cargo/src/lib.rs): This library contains the code that is tested in the benches, and it adds smoke tests to ensure that the libraries being tested (including Slang) are working as expected.

All of the above except `slang_v2_wall_clock` use `valgrind`'s tools [Callgrind and DHAT](#callgrind-and-dhat) to measure
individual instructions and track memory usage. This is a very reliable way to measure performance,
since it's not affected by other processes or external factors. However, it has some details that
are worth mentioning, they're described in the [Callgrind and DHAT](#callgrind-and-dhat) section.

[projects]: #projects

### Benchmark naming

Each cargo benchmark identifier has the shape:

`{file}::{group}::{function} <project>:(<arguments>)`

- `{file}` is the bench binary: `slang`, `slang_v2`, or `comparison`.
- `{group}` is one of `cst` or `bindings` for `slang`; `phases` for `slang_v2`; or `parsers` for `comparison`.
- `{function}` is the pipeline stage (`parser`, `cursor`, `query`, `bindings_build`, …) for `slang`, the phase (`version_inference`, `parsing`, `semantic`, `queries`, `teardown`) for `slang_v2`, or the parser implementation (`slang`, `slang_v2`, `solar`, `tree_sitter`) for `comparison`.
- `<project>` is one of the entries in [`projects.json`](./projects.json), attached as a `#[bench::<project>("<project>")]` attribute on the function. Functions only list the projects they actually support; in `comparison`, that's how per-parser exclusions (e.g., tree-sitter cannot parse `uniswap`) are expressed.

For example, the name of the Slang V2 parsing benchmark over the `merkle_proof` project would be `slang_v2::phases::parsing merkle_proof:(parsing_setup("merkle_proof"))`. The Slang V1 binder-resolve benchmark for the same project would be `slang::bindings::resolve merkle_proof:(...)`.

**Note:** Since `bencher` uses the text output of `gungraun`, names are truncated (as shown above).

### The `slang_v2` phases

The [`slang_v2`](./cargo/benches/slang_v2/main.rs) suite measures everything a user of the public API pays for, split in five
phases, in the order a tool runs them:

- `version_inference`: inferring the language versions that the pragmas of each source admit, to pick the one to build the unit
  with. This runs before `CompilationUnit::create()`, and includes dropping the inferred constraints.
- `parsing`: parsing every source and building its IR. This is exactly the part of `CompilationUnit::create()` that runs in
  parallel, one task per file.
- `semantic`: resolving the imports, and running the semantic analysis. This is the rest of `CompilationUnit::create()`, which runs
  serially. Imports are resolved through the benchmark's own `ImportResolver`, an in-memory lookup that stands in for the one a
  user passes to `create()`, so its cost is measured too.
- `queries`: everything a tool built on top of Slang asks of the `CompilationUnit`: reading its diagnostics, exporting ABIs and
  storage layouts as JSON, walking and querying the AST, and navigating definitions and references. The unit is handed back
  without being dropped, so that `teardown` carries that cost on its own.
- `teardown`: dropping the unit, with everything it holds. Most of it is the allocator freeing memory.

Every phase builds the ones before it in its `setup`, outside the measurement. Together, the phases still measure all a user pays
for: `semantic` consumes the output of `parsing`, and `teardown` drops the unit `semantic` builds (`queries` queries a unit of its
own, since a unit computes nothing lazily that `teardown` would then have to drop). Keep in mind:

- Each benchmark's `setup` makes the calling thread the only worker of `rayon`'s global pool (`build_global`), so the benchmark runs
  on that one thread: under Valgrind, any other thread makes the measurements depend on scheduling. `parsing` still pays the
  overhead of scheduling its files through `rayon`.
- `queries` is one number on purpose, to keep the number of series small: a regression in one cheap query can hide under the
  others. To attribute one, read the per-function inclusive costs in the Callgrind output (or flame graph) of the `queries`
  benchmark; the [wall-clock suite](#wall-clock-benchmarks) also times the two AST walks on their own.
- Each phase is sensitive to whatever state the earlier phases leave behind in its `setup` (like the allocator's free lists, see
  [State of the system before the benchmark](#state-of-the-system-before-the-benchmark)), so a change in one phase can move the
  numbers of the next ones. Moving work from one phase to another also shows up as one going up and the other going down.
- DHAT's `At t-end` metrics should always be `0`, in every phase: whatever a phase returns is dropped by the harness before then.
  Anything else is a leak (or a lazily initialized static). `teardown` allocates nothing, so all its DHAT metrics are `0`: its cost
  only shows in Callgrind. Allocations whose call stack is deeper than DHAT's `--num-callers` (`500`, its maximum) are not
  attributed to the benchmark at all, though, and a few of the deepest expression-building stacks (in `cooldogs`) already are.

### Benchmarks on pull requests

Every pull request runs the whole `slang_v2` suite twice, in one job of
[`benchmark_cargo_slang_v2.yml`](../../../../.github/workflows/benchmark_cargo_slang_v2.yml): first on the PR's base commit
(`MODE=pr-base`), then on the PR itself (`MODE=pr-head`). Each arm is set up and built from its own commit. The base's report
becomes the only one on the PR's Bencher branch, and the head's is compared against it with the thresholds of
[`perf:cargo`](../../../../scripts/tasks/perf/cargo/Taskfile.yml) (1% on most measures), so every difference comes from the PR,
no matter how old its base or what `main` reported since. The result is posted to the PR
under the `Bencher Report (v2-pr)` check. PRs that only change files no `slang_v2` benchmark depends on (V1 crates,
documentation, or changesets) skip it: the workflow lists them under `paths-ignore`.

The other suites only build on PRs (a smoke test), and are recorded on each `main` push. Any of them can also run on a PR on
request, by adding its label: `ci:perf:slang`, `ci:perf:cmp`, or `ci:perf:npm`, or all of them with `ci:perf`. That runs the
whole suite as on `main` (`MODE=pr-extras`, without DHAT), and uploads it to the PR's Bencher branch, which starts
from the reports on `main`. The PR shows the differences against the latest one for the cargo suites, and against their average
for `npm`, whose wall-clock durations are noisy. Those reports may be older or newer than the PR's base, so the thresholds are
100,000%, and never alert.

### Callgrind vs DHAT

Every Valgrind-based cargo benchmark (all of them except [`slang_v2_wall_clock`](#wall-clock-benchmarks)) always runs [`callgrind`](https://kcachegrind.github.io/html/Home.html) (instructions, cache hits, estimated cycles). It can additionally run [`DHAT`](https://valgrind.org/docs/manual/dh-manual.html) for heap-allocation metrics, but DHAT is much slower, so we don't always run it:

- On `main` (and local `MODE=dry-run` runs): all three suites run DHAT.
- On every PR, both arms of the [`slang_v2` comparison](#benchmarks-on-pull-requests) (`MODE=pr-base` and `MODE=pr-head`) run DHAT.
- On the other suites' [PR benchmarks on request](#benchmarks-on-pull-requests) (`MODE=pr-extras`): DHAT never runs.

DHAT accuracy depends on its `num-callers` argument (see [`config.rs`](./cargo/src/config.rs)): `comparison` and `slang_v2` use the maximum (`500`) for accurate attribution, while `slang` (v1) is slow enough that it intentionally uses a smaller value (`12`) and accepts less accurate measurements.

The `perf:cargo` tasks map the mode to DHAT on/off by setting the `SLANG_PERF_SKIP_DHAT` environment variable on the benchmark process (a CLI flag on the bench binary isn't possible, since `iai-callgrind`'s `main!` owns argument parsing).

### Wall-clock benchmarks

Valgrind's counters are deterministic, which makes them useful for reliably detecting regressions on CI.
However, they don't work well when analyzing the full picture of a compilation unit with parallel phases.

The [`slang_v2_wall_clock`](./cargo/benches/slang_v2_wall_clock/main.rs) suite covers that gap. It
uses [`divan`](https://github.com/nvzqz/divan) to measure elapsed time while building a whole
`CompilationUnit` (parsing, IR building, and semantic analysis behind the public API), each of the
[phases](#the-slang_v2-phases) of the `slang_v2` suite on its own, and walking the AST of a unit that
is already built. Unlike in the `slang_v2` suite, they run on `rayon`'s global pool, so `parsing` shows
the per-file parallelism users get. Alongside each timing it reports throughput (MB/s and files/s),
so results stay comparable across [projects] of different sizes.

The suite also has a `thread_scaling` group, which runs one project on `rayon` pools of 1, 2, 4, 8,
and 16 threads. The `1` row is the single-thread baseline the others should be read against, so this is
where to check whether a newly parallel stage pays off — and whether more threads eventually start
costing more than they save.

Its `ast_visitor` and `ast_analysis` rows read differently: every thread of the pool walks the whole
AST of the same unit, so the work grows with the pool, and their throughput counts every walk. Up to
the number of cores, throughput should grow with the pool. One that stays flat or falls as threads
are added shows them contending over the unit they share. The time of a row says less: an iteration
lasts as long as its slowest thread, so on a machine with other load it grows with the pool even
when nothing contends.

Run them with:

```console
./bin/task perf:cargo:slang-v2-wall-clock
```

Arguments after `--` are forwarded to `divan`, which takes a substring filter and flags such as
`--sample-count` and `--max-time`:

```console
./bin/task perf:cargo:slang-v2-wall-clock -- uniswap --sample-count 50
```

Because wall time on shared CI runners is too noisy to alert on, this suite is not measured on CI yet.

## [`npm`](./npm/)

In the `cargo` benchmarks, we use metrics that are mostly resistant from interference from outside (like other libraries running on the same process). When testing with `npm`, we can't have that, so instead, for each project we run each library in its own process, orchestrated by a main process in Rust ([`src/main.rs`](./npm/src/main.rs)). This process collects the results and sends it back to infra to ship it to bencher.

The main process calls the node application in [`src/benchmarks`](./npm/src/benchmarks/main.mts). This app has different _subjects under tests_ (each library). For Slang, we return the total time, but we also break it in parsing, binding db creation, binding resolution, etc. For the other libraries we use the total time.

Since we're measuring clock time, we cold-run a couple of times, and take the average of the following runs.

## Projects

The configuration file [`projects.json`](./projects.json) contains the Solidity projects and files that are tested in the above benchmarks. The source for these projects correspond to contracts in Ethereum Mainnet, and they are downloaded from Sourcify (see [`fetch.rs`](./utils/src/fetch.rs)) into `target/benchmarks-inputs`, the first time they are needed. It's split in two sections:

- `projects`: This key contains full Solidity projects. The intention is to test the main entry point as defined by the project, and follow from there all of the dependencies.
- `files`: This key contains specific files to be tested, that are intended to be self-contained. Each file might or might not be the entrypoint of the Solidity project referred by the hash; for that reason, the entrypoint it must be specified with the `entrypoint` key.

## Callgrind and DHAT

Callgrind and DHAT are tools from the [Valgrind](https://valgrind.org/docs/manual/manual-intro.html)
framework.
Callgrind is a call-graph generating cache profiler, it tracks functions and their provenance, it can
be used to measure number of instructions, but also where those instructions come from.
DHAT is a heap profiler that tracks memory allocations and deallocations, by tagging them with the stack trace of the allocation.

We run these tools through the [`gungraun`](https://github.com/gungraun/gungraun) crate, which
is a benchmarking framework for Rust.

Its harness shells out to a `gungraun-runner` binary of the same version. That binary only supports Linux, so it is
pinned in [a Hermit environment of its own](./cargo/bin/hermit.hcl), which
[the crate's build script](./cargo/build.rs) points the harness at.

Because of the peculiarities of these tools, we have to take some care on how these benchmarks are run.

### How Callgrind works

Callgrind works by instrumenting the binary of the application, tracking every call and return and building a call graph of the
trace of the application. It reports how many instructions were executed, their relationship to the source code, and cache simulation.

The instruction count is exact and machine-independent, which is what makes these benchmarks reproducible across machines.
The cache-hit and estimated-cycle figures, on the other hand, come from a simulated machine model (a generic cache hierarchy)
rather than the real CPU the benchmark runs on, so they're best read as relative indicators rather than absolute truth.

We also pass `--collect-bus=yes`, so Callgrind reports `Ge` (global bus events): the number of atomic instructions executed.
Callgrind charges an atomic instruction as one, like any other, and runs threads serially, so neither the instruction count nor
the estimated cycles see what atomics cost on real hardware, especially when threads contend on them.

More information can be found in the [Callgrind manual](https://valgrind.org/docs/manual/cl-manual.html).

### How DHAT works

DHAT is a heap profiler that tracks memory allocations and deallocations, together with memory accesses.
DHAT tags every memory block with the stack trace at the moment of the allocation, that is, two blocks of memory allocated
at the same stack trace will be merged together.

Furthermore, DHAT tags memory accesses not by where they happen, but by where the memory that's being accessed was allocated,
which is very helpful to answer questions like "how is my program using the chunk of memory allocated at this point in the code?"

More information can be found in the [DHAT manual](https://valgrind.org/docs/manual/dh-manual.html).

### How gungraun works

`gungraun` launches a new process for each benchmark, and runs the benchmark through `valgrind` (including any `setup` or `teardown` stages).
The exception is the suite-wide `setup` given to `main!`, which `gungraun` runs once, natively, before any benchmark: that is where the benchmark inputs are downloaded (see below).
It collects the output of the different tools and processes it, so that what we report reflects only the benchmark function and not the
non-benchmark stages (like `setup`). Callgrind and DHAT achieve this in fundamentally different ways.

With Callgrind this is straightforward, and it needs no extra filtering at all. `gungraun` runs Callgrind with `--toggle-collect`
pointed at the benchmark function, so Callgrind starts with event collection turned off and
only counts instructions while execution is inside the benchmark function. The whole process is still _executed_ under Callgrind, but the
instructions in `setup`/`teardown` are never _counted_, and the reported total is simply Callgrind's `summary`/`totals` of collected events.

With DHAT, this is a bit more complicated, since the information is only tagged with the stack trace of the allocation, and we have to filter out the allocations that happen outside of the benchmark function.
The stack trace is not gathered by DHAT directly, but by `valgrind` itself, and the depth it records is bounded by the `--num-callers` option (which defaults to 12 and can be set to at most 500). See [the pitfall below](#valgrinds-num-callers-and-dhat-filtering) for why this matters.

### Pitfalls and common misconceptions

#### Reads of external memory

Because DHAT tracks memory accesses by the point of allocation, and `gungraun` filters out allocations using these tags, if a bit of memory
is allocated within the `setup` stage (e.g. the IR when benchmarking `semantic`), we don't track reads/writes to that memory within the
benchmark.

#### External reads of memory

Similar to above, if we read memory allocated in the actual benchmarking function outside of it (for example in a `teardown` stage),
we count those accesses.

What this means is, DHAT tracks how the memory allocated within the benchmarking function is used, regardless of where that use happens.

#### t-gmax may not be what you think

t-gmax is a single whole-process instant: the moment the total heap size reaches its global maximum. `gungraun` reports how many of the
bytes allocated inside the benchmarking function were still alive _at that instant_ — not a per-function peak.
This value should be meaningless to us: in some cases the `setup` stage allocates a lot more memory than the benchmark itself,
so the global peak happens before our benchmarking function starts (when none of our blocks exist yet), and we get a value of 0.

#### valgrind's `num-callers` and DHAT filtering

Because DHAT uses `valgrind`'s own system for tracking stack traces, the depth it records is bounded by the `--num-callers` option.
`valgrind` defaults this to 12 and caps it at 500; the deep-pipeline benches (`slang_v2` and `comparison`) raise it to the maximum,
500 (see [`config.rs`](./cargo/src/config.rs)), because slang's bench-body call chains (parser, IR builder, semantic) can run much
deeper than the default 12 frames.

`gungraun` decides whether an allocation belongs to the benchmark by looking for the bench function (the wrapper frame it injects)
in the allocation's recorded stack trace. If that frame sits deeper than `num-callers`, it falls off the recorded trace and `gungraun`
drops the allocation from the filtered results, even though it belongs in scope. Raising `num-callers` therefore tends to _increase_
the reported allocation totals (more deep frames get attributed in scope). Since 500 is `valgrind`'s hard maximum, there is no headroom
left if a chain ever runs deeper, so this filter remains inherently fragile.

Conversely, `slang` (v1) deliberately stays at the default of 12: raising it makes its already-slow benchmarks time out in CI.
Because v1's bench-body chains can run deeper than 12 frames, this means its DHAT allocation totals are knowingly under-attributed
(some in-scope allocations fall off the trace and are dropped); we accept that inaccuracy on v1 rather than the slowdown.

#### Non-determinism

Another gotcha we have to be careful about is non-determinism. Traditional benchmarks are run
multiple times in an attempt to recover average metrics, minimizing the effect of external
and internal factors.
One of many sources of factors (especially internal) is non-deterministic abstraction,
for example, `HashMap`s that use a random seed for their internal hashing function.

With `gungraun` we don't need (and we shouldn't) run the benchmarks multiple times,
since the measurements should have no external interference, and the benchmarks themselves
are quite slow.
However, internal non-determinism can still affect measurements, and we have to be careful about it.

To try and avoid these kinds of situations, [we're keeping](https://github.com/NomicFoundation/slang/pull/1850)
internal collections deterministic.
The benchmarks themselves should also be deterministic, for example, source files should
be processed in a [deterministic order](https://github.com/NomicFoundation/slang/pull/1583).

#### State of the system before the benchmark

Although determinism within the benchmark itself is important, we also need to be careful about
non-determinism outside (like in a `setup` stage).

For example, in [this case](https://github.com/NomicFoundation/slang/pull/1858) a `HashMap`
used when loading manifest dependencies, and dropped before
the actual benchmark, would leave the free-list in different states, essentially affecting
how the memory allocator behaves when the benchmark runs, and affecting the measurements.

Similarly, once a process has started a second thread, glibc's allocator switches to atomic operations for the rest of its lifetime,
so spawning threads in a `setup` stage inflates the benchmark's instruction count. This is why each suite downloads its inputs in the
suite-wide `main!(setup = ...)`, outside of the measured processes, instead of letting the first benchmark's `setup` download them
(with an HTTP client that spawns threads) whenever `target/benchmarks-inputs` is empty.
