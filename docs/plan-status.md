# UPAP v1 plan status

This is the durable plan record for the reference implementation. The original Cursor canvas “UPAP v1 规划” is kept in sync with this file.

Status as of reference implementation **0.3.0**. Protocol version remains **UPAP v1**.

## Phase status

| Phase | Status | What is in the repo | What is still open |
| --- | --- | --- | --- |
| P0 Spec freeze | Completed | English spec, Chinese companion, JSON Schema with payload definitions, error codes, core vocabulary | — |
| P1 Wire protocol and runtime | Completed | Local WebSocket JSON, hello/welcome, capability negotiation, timelines, layered arbitration, fake puppet | Same-layer channel mutex groups are not implemented; same-layer writes currently resolve by later sequence |
| P2 Conformance tests | Completed | Shared suite covers negotiate, degrade, interrupt, derive, speech, layered arbitration, visemes, and session rules | Mutex-group conflict cases wait on the unfinished mutex-group work |
| P3 Live2D adapter | Partial | Parameter/expression mapping, lipsync, degrade, `model3.json` / `cdi3.json` inspection, `native_snapshot()` | Official Cubism binding is deferred. Cubism SDK is not open source and is not bundled |
| P4 VRM adapter | Partial | Blendshape/head/blink/lipsync mapping, `.vrm` / GLB inspection | Native window rendering and a wgpu/glTF renderer are deferred |
| P5 Minimal desktop-pet host | Completed | Same host logic switches Live2D and VRM for speech, nod, derived wink-tilt, and interrupt. Browser inspector is the v1 view | Native window rendering is deferred with the adapter renderers |
| P6 Thin SDK and docs | Partial | Rust host SDK, TypeScript/web SDK, mapping format, quickstart, integrate guide, `upap-debug`, `capability_tools` | Dedicated adapter SDK is not shipped. Adapters currently expose `PuppetBackend` and mapping files |

## Original plan items still open

These were in the original plan and are not closed by 0.3.0:

- Official Live2D Cubism binding
- VRM native rendering and a native desktop window
- Adapter SDK for third-party backends
- Same-layer channel mutex-group conflicts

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
