# Getting a real WoT Blitz resource sample

The repo currently contains only source code and project-authored metadata. It does not contain game assets.

A reproducible research path is:

1. Use the upstream `gc-download` tool in a disposable Linux environment (for example, GitHub Codespaces).
2. Select the Wargaming backend and inspect `WOTB.WW.PRODUCTION`.
3. List the available version parts before downloading anything.
4. Use remote archive listing/extraction to identify a small metadata resource related to IS-7 (for example a vehicle XML definition).
5. Keep the extracted file in the Codespace or a private local workspace; do not commit proprietary payloads to this repository.
6. Record only non-sensitive metadata: game version, internal path, byte length, hash, and parser outcome.

Example commands from the upstream README (confirm current CLI syntax before running):

```sh
gc-download games -b wgc
gc-download -b wgc list WOTB.WW.PRODUCTION
gc-download -b wgc list WOTB.WW.PRODUCTION --files client
```

The exact part name and internal path vary by build. Do not assume that a path seen in an older update still exists in the current version.

## Important

- Do not provide GitHub Actions with Apple certificates, App Store credentials, game account passwords, or private tokens in source files.
- Do not use CI to download and publish proprietary game assets.
- CDN availability is not proof that a resource is licensed for redistribution.
- The current iPad App Store client remains sandboxed; this workflow is for offline format research, not injecting files into the game.
