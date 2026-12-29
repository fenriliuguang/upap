# Architecture

```text
desktop pet / inspector / future AI binding
        |  intent, tracks, capability query, state
        v
UPAP WebSocket  ws://127.0.0.1:18765/upap/v1
        v
Rust runtime: timeline, blend, arbitration, degrade, idle
        v
Live2D adapter / VRM adapter
        v
native parameters or blendshapes
        v
software renderer / wgpu textured VRM / optional Cubism Core / native window
```

The host never sends `ParamAngleX` or `Blink_L`. Those names exist only in adapter mapping files.

Cubism and other closed runtimes bind through the adapter's native snapshot. The Live2D adapter exposes `CubismSink` and can write a JSON sidecar for a licensed Cubism process. When the user supplies Cubism Core, `crates/upap-cubism` loads that library at runtime. The protocol does not depend on Cubism, and Core is not bundled.

The desktop-pet host can open a native window and draw the current native snapshot with `crates/upap-render`. Without a model file it uses the software face renderer. With `--vrm` it loads glTF/VRM meshes and textures, applies skins when the asset has joints, poses humanoid head and neck bones from `Head.yaw` / `Head.pitch` / `Head.roll`, applies VRM 0.x blendshapes or VRM 1.0 expression binds from the native snapshot, applies expression material color binds, UV transforms, emission color binds, shade color binds, rim color binds, matcap color binds, and outline color binds, applies VRM outline widths and outline width multiply textures, applies VRM shade multiply textures, applies VRM rim multiply textures, applies VRM matcap textures, applies VRM emission multiply textures, applies VRM UV animation, applies VRM MToon shading shift and toony, applies VRM 0.x shading grade textures and VRM 1.0 shading shift textures, applies VRM rim fresnel and lift, applies VRM rim lighting mix, applies VRM outline lighting mix, applies VRM GI equalization, applies VRM normal maps, applies VRM 0.x receive-shadow rate and VRM 0.x receive-shadow multiply textures and VRM 1.0 renderer shadow reception, applies VRM 0.x light-color attenuation, applies VRM 0.x outline scaled max distance, applies VRM 0.x outline color mode, applies VRM cull mode, applies VRM cutoff, applies VRM blend mode, applies VRM render queue offset, applies VRM first-person mesh annotations, applies VRM first-person camera offsets, applies VRM spring bones, applies VRM 1.0 node constraints, applies VRM look-at range maps, applies glTF sampler wrap and filter, applies KHR_materials_unlit and VRM 0.x Unlit shaders, applies glTF COLOR_0 vertex colors, applies glTF COLOR_1 vertex colors, applies glTF COLOR_2 vertex colors, applies glTF COLOR_3 vertex colors, applies glTF COLOR_4 vertex colors, applies glTF COLOR_5 vertex colors, applies glTF COLOR_6 vertex colors, applies glTF COLOR_7 vertex colors, applies glTF COLOR_8 vertex colors, applies glTF COLOR_9 vertex colors, applies glTF COLOR_10 vertex colors, applies glTF COLOR_11 vertex colors, applies glTF COLOR_12 vertex colors, applies glTF COLOR_13 vertex colors, applies glTF COLOR_14 vertex colors, applies glTF COLOR_15 vertex colors, applies glTF COLOR_16 vertex colors, applies glTF COLOR_17 vertex colors, applies glTF COLOR_18 vertex colors, applies glTF COLOR_19 vertex colors, applies glTF COLOR_20 vertex colors, applies glTF COLOR_21 vertex colors, applies glTF COLOR_22 vertex colors, applies glTF COLOR_23 vertex colors, applies glTF COLOR_24 vertex colors, applies glTF COLOR_25 vertex colors, applies glTF COLOR_26 vertex colors, applies glTF COLOR_27 vertex colors, applies glTF COLOR_28 vertex colors, applies glTF COLOR_29 vertex colors, applies glTF COLOR_30 vertex colors, applies glTF COLOR_31 vertex colors, applies glTF COLOR_32 vertex colors, applies glTF COLOR_33 vertex colors, applies glTF COLOR_34 vertex colors, applies glTF COLOR_35 vertex colors, applies glTF COLOR_36 vertex colors, applies glTF COLOR_37 vertex colors, applies glTF occlusionTexture, applies glTF metallicRoughnessTexture, applies glTF metallicFactor and roughnessFactor, applies glTF KHR_texture_transform, applies glTF TEXCOORD_1 and textureInfo.texCoord, applies glTF TEXCOORD_2, applies glTF TEXCOORD_3, applies glTF TEXCOORD_4, applies glTF TEXCOORD_5, applies glTF TEXCOORD_6, applies glTF TEXCOORD_7, applies glTF TEXCOORD_8, applies glTF TEXCOORD_9, applies glTF TEXCOORD_10, applies glTF TEXCOORD_11, applies glTF TEXCOORD_12, applies glTF TEXCOORD_13, applies glTF TEXCOORD_14, applies glTF TEXCOORD_15, applies morph position and normal deltas, snaps binary expressions, applies VRM expression overrides for blink, look-at, and mouth, expands `LookX` / `LookY` onto look-at shapes, and draws with wgpu. If a model has no look blendshapes, eye meshes on humanoid eye bones rotate with gaze. With `--live2d` and a user-supplied Core, it updates Cubism parameters and draws the textured drawables. The browser inspector shows the same host-rendered frame.

When a model file is supplied, adapters declare only the channels and expressions that file can actually drive. Missing split-eye, viseme, or action names degrade when a rule exists.

Same-layer mutex groups keep exclusive channels, such as visemes, from staying active together. A later write wins on that layer; a single request that names two members of the same group is rejected with `conflict`.

Third-party backends can use the adapter SDK in `sdk/adapter` for mapping files, capability helpers, and a mapped software puppet.

Capabilities now carry action and channel semantics, derive rules, overlapping speech flags, stream clocking, `localMotion`, and `puppet.changed` after a loaded puppet is replaced. Controllers, including language models, choose actions by meaning and re-read capabilities after a skin change. Rendering and skin-package format stay with the host.

`upap-debug` is the local controller debugger. Hosts and future AI bindings can also read `capability_tools()` instead of inventing engine-specific commands. Official MCP binding stays out of v1.
