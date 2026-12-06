# Resource research notes

## DVPL SmartDLC container

The currently documented 20-byte footer is:

| Offset in footer | Type | Meaning |
|---:|---|---|
| 0 | u32 little-endian | uncompressed/input size |
| 4 | u32 little-endian | stored/compressed payload size |
| 8 | u32 little-endian | CRC32 of stored payload |
| 12 | u32 little-endian | compression: 0 none, 1 LZ4, 2 LZ4-HC, 3 RFC1951 |
| 16 | 4 bytes | ASCII `DVPL` |

The payload precedes the footer. The parser verifies the marker, exact payload length and CRC32 before attempting decoding.

References:
- https://github.com/Maddoxkkm/dvpl_converter/blob/master/readme.md
- https://github.com/Jylpah/dvplc
- https://github.com/Endg4meZer0/dvpl-go-tools

## Wargaming CDN research

The open-source `gc-download` project documents WGC support for the worldwide WoT Blitz app ID `WOTB.WW.PRODUCTION`. It can inspect version/part metadata and remotely list or extract individual paths from DSPKG archives using HTTP range requests.

Upstream project: https://github.com/OpenKorabli/gc-download

This repository does not mirror or commit proprietary game payloads. Keep extracted resources local and use only for authorized analysis. Do not upload game files, account tokens, certificates, or personal data here.

## Current limitations

- DVPL compression 0, LZ4 and LZ4-HC are implemented in the Rust core; RFC1951 is identified but not decoded.
- SC2/SCG, PVR, ASTC and DDS need independent specifications and fixtures before claiming support.
- CDN metadata access and extraction are not yet integrated into this application.
- No mechanism is established for loading modified assets into the App Store iPad client. The app must not claim otherwise.
