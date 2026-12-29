# UPAP

Universal Puppetry Abstraction Protocol.

通用傀儡抽象协议。宿主只根据形象注册的动作和通道发控制，Live2D、VRM 及其他后端留在适配器后面。

Hosts control virtual puppets through registered actions and channels. Live2D, VRM, and later backends stay behind adapters.

## Language policy

- Protocol and first executable description: Rust
- Web inspector: TypeScript/JavaScript in the browser
- Live2D Cubism SDK is not bundled; it is separately licensed and not open source

Canonical spec: [`spec/upap-v1.md`](spec/upap-v1.md)  
Chinese companion: [`spec/upap-v1.zh-CN.md`](spec/upap-v1.zh-CN.md)

## Quick start

```bash
cargo test --workspace
cargo run -p upap-desktop-pet -- --backend live2d --demo
cargo run -p upap-desktop-pet -- --backend vrm --demo
cargo run -p upap-desktop-pet -- --backend live2d --serve-only
cargo run -p upap-desktop-pet -- --backend live2d --window
cargo run -p upap-desktop-pet -- --backend vrm --vrm /path/to/avatar.vrm --window
cargo run -p upap-desktop-pet -- --backend live2d --live2d /path/to/model --cubism-core /path/to/libLive2DCubismCore.so --window
cargo run -p upap --bin upap-debug -- --demo
```

Then open `http://127.0.0.1:18766/` and connect.

中文步骤见 [`docs/quickstart.zh-CN.md`](docs/quickstart.zh-CN.md)。

Default protocol endpoint: `ws://127.0.0.1:18765/upap/v1`

## Workspace

- `crates/upap-proto` protocol types
- `crates/upap-runtime` timelines, arbitration, degradation
- `crates/upap` WebSocket server
- `adapters/live2d` Live2D parameter surface
- `adapters/vrm` VRM blendshape and look-at surface for VRM 0.x and VRM 1.0
- `host/desktop-pet` minimal host, native window, and browser inspector
- `crates/upap-render` software face renderer and wgpu textured VRM/glTF renderer with skinning, morph normals, expression material colors, UV transforms, UV animation, MToon shading shift/toony, shading grade textures, shading shift textures, rim fresnel/lift, rim lighting mix, outline lighting mix, GI equalization, normal maps, receive-shadow rate, receive-shadow multiply textures, light-color attenuation, outline scaled max distance, outline color mode, cull mode, cutoff, blend mode, render queue offset, first-person mesh annotations, first-person camera offsets, spring bones, node constraints, look-at range maps, glTF sampler wrap/filter, unlit materials, glTF COLOR_0 vertex colors, glTF COLOR_1 vertex colors, glTF COLOR_2 vertex colors, glTF COLOR_3 vertex colors, glTF COLOR_4 vertex colors, glTF COLOR_5 vertex colors, glTF COLOR_6 vertex colors, glTF COLOR_7 vertex colors, glTF COLOR_8 vertex colors, glTF COLOR_9 vertex colors, glTF COLOR_10 vertex colors, glTF COLOR_11 vertex colors, glTF COLOR_12 vertex colors, glTF COLOR_13 vertex colors, glTF COLOR_14 vertex colors, glTF COLOR_15 vertex colors, glTF COLOR_16 vertex colors, glTF COLOR_17 vertex colors, glTF COLOR_18 vertex colors, glTF COLOR_19 vertex colors, glTF COLOR_20 vertex colors, glTF COLOR_21 vertex colors, glTF COLOR_22 vertex colors, glTF COLOR_23 vertex colors, glTF COLOR_24 vertex colors, glTF COLOR_25 vertex colors, glTF COLOR_26 vertex colors, glTF COLOR_27 vertex colors, glTF COLOR_28 vertex colors, glTF COLOR_29 vertex colors, glTF COLOR_30 vertex colors, glTF COLOR_31 vertex colors, glTF COLOR_32 vertex colors, glTF COLOR_33 vertex colors, glTF COLOR_34 vertex colors, glTF COLOR_35 vertex colors, glTF COLOR_36 vertex colors, glTF COLOR_37 vertex colors, glTF occlusionTexture, glTF metallicRoughnessTexture, glTF metallicFactor / roughnessFactor, glTF KHR_texture_transform, glTF TEXCOORD_1 / textureInfo.texCoord, glTF TEXCOORD_2, glTF TEXCOORD_3, glTF TEXCOORD_4, glTF TEXCOORD_5, glTF TEXCOORD_6, glTF TEXCOORD_7, glTF TEXCOORD_8, glTF TEXCOORD_9, glTF TEXCOORD_10, glTF TEXCOORD_11, glTF TEXCOORD_12, glTF TEXCOORD_13, glTF TEXCOORD_14, glTF TEXCOORD_15, emission colors, emission multiply textures, shade colors, shade multiply textures, rim colors, rim multiply textures, matcap colors, matcap textures, outline colors, outline widths, outline width multiply textures, binary expressions, and expression overrides
- `crates/upap-cubism` optional Cubism Core loader; the Core library is user-supplied
- `sdk/rust` thin controller SDK and capability tool descriptors
- `sdk/ts` thin TypeScript/web controller SDK
- `sdk/adapter` adapter SDK for mapping files and third-party backends
- `upap-debug` interactive controller debugger

接入说明见 [`docs/integrate.zh-CN.md`](docs/integrate.zh-CN.md)。

计划进度见 [`docs/plan-status.md`](docs/plan-status.md)（中文对照：[`docs/plan-status.zh-CN.md`](docs/plan-status.zh-CN.md)）。

## License

This project is licensed under the [Apache License 2.0](LICENSE).

本项目使用 [Apache License 2.0](LICENSE)。

Contributing: [`CONTRIBUTING.md`](CONTRIBUTING.md)  
Security: [`SECURITY.md`](SECURITY.md)
