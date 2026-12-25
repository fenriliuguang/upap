# UPAP v1 plan status

This is the durable plan record for the reference implementation. The Cursor canvas “UPAP v1 规划” for 0.6.0 is kept in sync with this file: https://cursor.com/canvas/store-e5e1fa74-2e8c-4896-8b98-56fec38a75ed/0aeed2a7-d74e-4cc2-b16b-21d2d9330f75

Status as of reference implementation **0.6.0**. Protocol version remains **UPAP v1**.

## Phase status

| Phase | Status | What is in the repo | What is still open |
| --- | --- | --- | --- |
| P0 Spec freeze | Completed | English spec, Chinese companion, JSON Schema with payload definitions, error codes, core vocabulary, mutex groups | — |
| P1 Wire protocol and runtime | Completed | Local WebSocket JSON, hello/welcome, capability negotiation, timelines, layered arbitration, same-layer channel mutex groups, fake puppet | — |
| P2 Conformance tests | Completed | Shared suite covers negotiate, degrade, interrupt, derive, speech, layered arbitration, visemes, session rules, and mutex-group conflicts | — |
| P3 Live2D adapter | Partial | Parameter/expression mapping, lipsync, degrade, `model3.json` / `cdi3.json` inspection, `native_snapshot()`, Cubism sink and JSON sidecar | Official Cubism SDK runtime is still external. Cubism SDK is not open source and is not bundled |
| P4 VRM adapter | Completed | Blendshape/head/blink/lipsync mapping, `.vrm` / GLB inspection, viseme mutex groups, textured glTF/VRM playback with wgpu | — |
| P5 Minimal desktop-pet host | Completed | Same host logic switches Live2D and VRM for speech, nod, derived wink-tilt, and interrupt. Browser inspector and a native window are both available. `--vrm` draws the loaded textured asset | — |
| P6 Thin SDK and docs | Completed | Rust host SDK, TypeScript/web SDK, adapter SDK, mapping format, quickstart, integrate guide, `upap-debug`, `capability_tools` | — |

## Original plan items still open

These were in the original plan and are not closed by 0.6.0:

- Official Live2D Cubism SDK runtime inside this repository

0.6.0 loads `.vrm` / glTF meshes and textures, applies native blendshapes, and renders with wgpu. A CPU mesh fallback is used only when no wgpu adapter is available. A licensed Cubism process can poll `CubismSnapshot` JSON written by `--cubism-out`.

## Out of scope for v1

- Audio transport and TTS
- Inochi2D reference adapter
- LAN discovery and cross-device sessions
- Multi-puppet scenes
- Full-body and finger performance
- Official MCP binding

`capability_tools` is a thin host/AI helper. It is not the official MCP binding.

## Language and license notes

- Protocol and first executable description: Rust
- Web inspector and TypeScript SDK: TypeScript/JavaScript
- Live2D Cubism SDK stays outside this repository because it is separately licensed and not open source
- Repository license: [Apache-2.0](../LICENSE)
