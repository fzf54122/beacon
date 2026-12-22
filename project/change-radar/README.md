# Beacon — AI Change Radar

**Beacon** is a local-first desktop-browser experience for tracking official AI model, API, and developer-tool updates. Subscribe to product packs, check verified publisher feeds, and inspect every change beside its original source.

> This repository implements the app in Rust, as explicitly authorized. The original `plan.md` names Rattle, but Rattle's HTTPS, storage, parser and UI feasibility gate was not met in this environment. This is not a claim that the Rattle plan was implemented unchanged.

## Current 1.0 scope

- Official-source catalog with two default-enabled release feeds and additional plan-derived sources available to opt in.
- RSS/Atom parsing, bounded response/item sizes, source-level failures, HTTPS-only requests, TLS verification, redirects disabled, and conditional ETag requests.
- Stable source/item keys, first-check baseline, repeat suppression, changed-content detection, local read/star/hide states.
- Local JSON store with schema version and atomic replacement; no account or cloud service.
- Loopback-only browser UI at `http://127.0.0.1:8765`.
- No LLM enrichment, custom URL input, HTML scraper, auto-poll scheduler, import/export or multi-user service.

Sources marked disabled are catalog candidates only. The configured RSS/Atom endpoint must return a feed; a regular HTML changelog page is not silently treated as parsed. Check status is saved per source.

## Run

Requires Rust 1.85 or newer.

```sh
cargo run --release --locked
```

Open <http://127.0.0.1:8765>. Data is stored at `~/.local/share/change-radar/store.json`. Override with `CHANGE_RADAR_DATA=/absolute/path/store.json`.

## Verify

```sh
cargo fmt -- --check
cargo test --locked
cargo build --release --locked
```

## Project naming

The portfolio uses short canonical product slugs. The app is named **Beacon**, with repository slug `beacon`; the portfolio adds its star at `https://fzf54122.github.io/beacon/`.
