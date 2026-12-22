# Beacon 1.0 release scope

Beacon is a local-first Rust application. It deliberately implements the deterministic and source-traceable core from `plan.md`; optional LLM enrichment is not enabled.

## Included

- Versioned source catalog with model/API and developer-tool packs.
- HTTPS-only, bounded, no-redirect fetches with timeout and ETag support.
- RSS/Atom parsing with bounded feed/item counts and source-level error isolation.
- Stable observation keys, first-check baseline, duplicate suppression and content revision detection.
- Evidence-backed deterministic category and urgency assessment. Unknown impact remains `confirm` / `影响待确认`.
- JSON persistence with schema version, validated import, deterministic `.bak` backup export, and temporary-file + `fsync` + rename replacement.
- Read, star, hide, source enable/disable, disabled custom HTTPS feed registration, and JSON backup export.
- Loopback-only browser UI, local low-frequency scheduler, and explicit data-locality messaging.

## Intentionally not included in this release

- Generic HTML scraping. Candidate HTML URLs remain disabled and are never silently parsed as feeds.
- Cloud accounts, telemetry, notifications, remote storage or automatic model calls.
- Formal Rattle proofs. The project language was changed to Rust only with user authorization after the Rattle feasibility gate could not be run in this environment.
- A release installer or cross-platform packaging. The supported build target is the Rust toolchain on the host where Beacon runs; packaging remains the release caveat.
- Automatic LLM summaries, arbitrary HTML scraping, and formal Rattle proofs remain explicitly out of scope; this Rust release is not evidence that the original Rattle feasibility gate passed.

Import helpers parse a complete JSON snapshot, reject malformed data and unsupported schema versions, and return it without mutating the active store. Backup export writes the validated snapshot to the store path with a `.bak` suffix. These are adapter helpers; this release does not add an HTTP import route.

## Checks

```sh
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```
