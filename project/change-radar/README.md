# Beacon — AI Change Radar

**Beacon** is a local-first desktop-browser experience for tracking official AI model, API, and developer-tool updates. Subscribe to product packs, check verified publisher feeds, and inspect every change beside its original source.

> This repository implements the app in Rust, as explicitly authorized. The original `plan.md` names Rattle, but Rattle's HTTPS, storage, parser and UI feasibility gate was not met in this environment. This is not a claim that the Rattle plan was implemented unchanged.

## Current 1.0 scope

- Official-source catalog with two default-enabled release feeds and additional plan-derived sources available to opt in.
- RSS/Atom parsing, bounded response/item sizes, source-level failures, HTTPS-only requests, TLS verification, redirects disabled, and conditional ETag requests.
- Stable source/item keys, first-check baseline, repeat suppression, changed-content detection, local read/star/hide states.
- Local JSON store with schema version, atomic replacement, validated import, and a deterministic `.bak` backup sidecar; no account or cloud service.
- Loopback-only browser UI at `http://127.0.0.1:8765`.
- No LLM enrichment, HTML scraper, or multi-user service. Import/export helpers validate schema version before accepting data, low-frequency auto-polling and RSS/Atom custom sources are included; arbitrary HTML URLs remain disabled.

Sources marked disabled are catalog candidates only. The configured RSS/Atom endpoint must return a feed; a regular HTML changelog page is not silently treated as parsed. Check status is saved per source.

## Run

Requires Rust 1.85 or newer.

```sh
cargo run --release --locked
```

Open <http://127.0.0.1:8765>. Data is stored at `~/.local/share/change-radar/store.json`. Override with `CHANGE_RADAR_DATA=/absolute/path/store.json`. The scheduler defaults to 6 hours; set `BEACON_POLL_MINUTES` (minimum 60) or `BEACON_NO_SCHEDULER=1`. Adapter callers can export a validated snapshot to `store.json.bak` and import JSON only when its schema version is supported; import does not mutate the active store until the caller saves it.

## Verify

```sh
cargo fmt -- --check
cargo test --locked
cargo build --release --locked
```

## Project naming

The portfolio uses short canonical product slugs. The app is named **Beacon**, with repository slug `beacon`; the portfolio adds its star at `https://fzf54122.github.io/beacon/`.

Packaging caveat: Beacon currently ships as a Rust source/build target, not as a release installer or cross-platform packaged binary. The supported deployment is the Rust toolchain on the host where it runs.
