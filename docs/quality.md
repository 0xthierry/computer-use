# Quality gate

`computer-use` should be easy for future coding agents to improve without relying on manual review for every change. The quality gate gives one repeatable command that checks formatting, linting, tests, helper compilation, project metrics, and optional advisory tools.

## Commands

Human-readable quality gate:

```bash
scripts/quality.sh
```

Machine-readable quality gate:

```bash
scripts/quality.sh --json
```

Metrics only:

```bash
python3 scripts/metrics.py
python3 scripts/metrics.py --json
```

Metrics self-test:

```bash
python3 scripts/metrics.py --self-test
```

Generated logs and JSON reports are written under `target/quality/latest/`, which is ignored by git.

## Hard gates

`scripts/quality.sh` exits non-zero when any hard gate fails:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `scripts/build-helper-swiftc.sh`
- `python3 scripts/metrics.py --json`

SwiftPM is currently blocked by the local Command Line Tools manifest issue documented in `docs/swiftpm-blocker.md`, so helper validation intentionally uses direct `swiftc` via `scripts/build-helper-swiftc.sh`.

## Advisory checks

If installed, the quality gate also runs:

- `cargo llvm-cov --workspace --all-targets --summary-only`
- `cargo audit --no-fetch --stale`
- `cargo deny check --disable-fetch`
- `cargo machete`

The audit/deny invocations use local advisory data only so the quality gate does not require network access.

Missing optional tools do not fail the gate. The script reports install hints instead:

```bash
cargo install cargo-llvm-cov
cargo install cargo-audit
cargo install cargo-deny
cargo install cargo-machete
```

Optional line-count tools can be useful locally, but `metrics.py` does not depend on them:

```bash
brew install scc
```

Failures from installed optional tools are reported as advisory at this stage. Treat security or dependency findings as important, but they are not yet hard blockers.

## Metrics thresholds

`metrics.py` scans:

- `crates/**/*.rs`
- `helper/**/*.swift`
- `scripts/**/*.py`
- `scripts/**/*.sh`

It excludes `target/`, `.git/`, and Swift `.build/` directories.

Current hard thresholds:

| Metric | Threshold | Why |
| --- | ---: | --- |
| File LOC | 400 | Large files hide unrelated responsibilities and are hard for agents to edit safely. |
| Estimated function LOC | 80 | Long functions need focused tests and narrower responsibilities. |
| Per-file complexity score | 40 | Branch-heavy files deserve refactoring or extra tests. |
| Forbidden Rust markers in non-test source | no `todo!`, `unimplemented!`, `panic!`, `dbg!` | Production-shaped source should fail clearly, not contain scaffolding panics/debug macros. |

Advisory warnings:

- Rust `unwrap(` and `expect(` in non-test source.
- Swift `try!`, force-unwrap-like `!`, `fatalError(`, `TODO`, and `FIXME`.

Warnings contribute to hotspot severity but do not fail the metrics gate yet.

## JSON output

`python3 scripts/metrics.py --json` includes:

```json
{
  "status": "pass|fail",
  "summary": {},
  "thresholds": {},
  "failedChecks": [],
  "hotspots": [],
  "recommendedFilesToImprove": []
}
```

`scripts/quality.sh --json` wraps check results, optional-tool status, metrics output, and top hotspots in a single report.

## How agents should use this

Before changing code:

1. Run `scripts/quality.sh --json` to see current hotspots and known failures.
2. Read `topFilesToImprove` and `topHotspots`.
3. If the gate is already failing, avoid making the same failures worse.

After changing code:

1. Run `cargo test --workspace` for quick feedback.
2. Run `scripts/build-helper-swiftc.sh` if Swift/helper code changed.
3. Run `scripts/quality.sh` before handoff.
4. Report exact failures instead of claiming success when the gate is red.

## How to improve hotspots

- Split large CLI files into modules such as command schema, handlers, output, and daemon/client wiring.
- Move command handlers behind narrow functions with unit tests.
- Add tests around protocol, policy, config, and doctor behavior before refactoring.
- Avoid `unwrap`/`expect` in library code; return typed errors or clear `Result` values.
- Keep helper platform calls behind narrow Swift interfaces so Accessibility, ScreenCaptureKit, and CGEvent behavior can be smoke-tested independently.
- For complex files, reduce branching first, then add workflow-level tests for user-visible behavior.

## Current status

The quality gate is expected to pass on the current implementation. The former large-file/complexity hotspots were refactored into focused Rust modules and smaller Swift helper modules.

Current advisory hotspots are mostly Swift force-cast/force-unwrap markers around CoreFoundation/Accessibility APIs. They are tracked as warnings, not hard failures. Prefer reducing those over time by adding narrower CoreFoundation type-checking helpers and tests.
