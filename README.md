# Blitz Skin Changer

A local asset research and skin-library project for World of Tanks Blitz (Wargaming).
Target: iPadOS 26, no jailbreak.

## Scope and safety

This project starts as an offline resource inspector and texture library. It does not modify
the installed App Store game, inject code, bypass platform security, or promise that custom
assets can be loaded by the official iOS client. Any game integration remains a research
question until a supported, permitted mechanism is demonstrated.

Use only assets you are authorized to access and redistribute. Do not commit proprietary
game files, account data, certificates, or extracted commercial assets to this repository.

## Repository layout

- `crates/dvpl-core` — safe DVPL container inspection and validation.
- `crates/dvpl-inspect` — command-line inspector with optional safe decode-to-new-file.
- `crates/skin-library` — versioned JSON skin manifests with path-traversal and metadata validation.
- `docs/RESOURCE-RESEARCH.md` — reproducible resource acquisition/research notes.
- `data/tanks/` — project-authored tank metadata (no game asset payloads).
- `tests/fixtures/` — synthetic test fixtures only.
- `tools/` — helper scripts and documented workflows.

## Build

Requires Rust stable:

```sh
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Current status

The initial repository scaffold is being established. Format support will be added only with
documented, testable specifications and synthetic fixtures. A parser recognizing a file
signature is not proof that the full asset format is supported.


## iPad web app (first usable UI)

The `app/` directory contains a local-first PWA shell for Safari:
- Create skin entries with a tank identifier and notes.
- Import multiple PNG, JPEG, or WebP reference textures.
- Preview images and inspect their dimensions.
- Store entries and image data in browser IndexedDB.
- Export one skin manifest or the full local library as JSON.
- Cache the application shell for offline reopening after its first successful load.

To run locally, serve the repository's `app/` directory over HTTP (for example with any static file server) and open its URL in Safari. For an iPad home-screen shortcut, use Safari's Share menu and choose Add to Home Screen.

This is a local organiser and preview tool, not a game patcher. It does not access or modify the installed WoT Blitz app. The first UI version stores images in the browser's site storage; clearing Safari website data can erase that local library, so export backups regularly.
