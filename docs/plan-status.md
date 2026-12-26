# UPAP v1 plan status

This is the durable plan record for the reference implementation. The Cursor canvas “UPAP v1 规划” is kept in sync with this file: https://cursor.com/canvas/store-e5e1fa74-2e8c-4896-8b98-56fec38a75ed/b7bbde3e-c999-4f84-afe3-c07d082d7b6d

Status as of reference implementation **0.29.0**. Protocol version remains **UPAP v1**.

## Phase status

| Phase | Status | What is in the repo | What is still open |
| --- | --- | --- | --- |
| P0 Spec freeze | Completed | English spec, Chinese companion, JSON Schema with payload definitions, error codes, core vocabulary, mutex groups | — |
| P1 Wire protocol and runtime | Completed | Local WebSocket JSON, hello/welcome, capability negotiation, timelines, layered arbitration, same-layer channel mutex groups, fake puppet | — |
| P2 Conformance tests | Completed | Shared suite covers negotiate, degrade, interrupt, derive, speech, layered arbitration, visemes, session rules, and mutex-group conflicts | — |
| P3 Live2D adapter | Completed | Parameter/expression mapping, lipsync, degrade, `model3.json` / `cdi3.json` inspection, `CubismSink`, JSON sidecar, optional user-supplied Cubism Core runtime and textured Live2D playback | Cubism Core itself stays outside this repository because it is separately licensed and not redistributable |
| P4 VRM adapter | Completed | Blendshape/head/blink/lipsync/look-at mapping, `.vrm` / GLB inspection for VRM 0.x and VRM 1.0, viseme mutex groups, skinned textured glTF/VRM playback with wgpu, morph position and normal deltas, humanoid head/neck pose, expression material color binds, expression UV transforms, expression emission color binds, expression shade color binds, expression rim color binds, expression matcap color binds, expression outline color binds, outline widths, outline width multiply textures, shade multiply textures, rim multiply textures, matcap textures, emission multiply textures, UV animation, MToon shading shift/toony, shading grade textures, shading shift textures, rim fresnel/lift, binary expressions, expression overrides | — |
| P5 Minimal desktop-pet host | Completed | Same host logic switches Live2D and VRM. Browser inspector shows the host-rendered frame. `--vrm` draws the textured asset. `--live2d` draws Cubism drawables when a user-supplied Core is present | — |
| P6 Thin SDK and docs | Completed | Rust host SDK, TypeScript/web SDK, adapter SDK, mapping format, quickstart, integrate guide, `upap-debug`, `capability_tools` | — |

## Original plan items still open

The original v1 plan items are closed in 0.7.0. Cubism Core is loaded at runtime from a path the user supplies. This repository still does not bundle or redistribute Cubism.

0.7.0 loads a `.model3.json` asset through that Core, applies adapter parameters and expression files, and draws the resulting drawables. Without Core, Live2D keeps the parameter surface, software face, and `--cubism-out` sidecar.

0.8.0 closes a remaining VRM execution gap: inspection already read VRM 1.0 `VRMC_vrm` expressions, but mapping and textured playback still expected VRM 0.x blendshape names and mesh indices. The adapter now aliases `A`/`aa`, `Blink_L`/`blinkLeft`, and VRM 0.x preset names, and the renderer resolves VRM 1.0 `morphTargetBinds.node` to the mesh on that node.

0.9.0 closes the remaining VRM gaze gap: the inspector and software face already moved the eyes from `gaze.x` / `gaze.y`, but textured playback only wrote `LookX` / `LookY` and never drove VRM look-at. The adapter now expands those channels onto `LookLeft`/`lookLeft` and the other look shapes. The renderer applies the same expansion, and if a model has no look blendshapes it rotates humanoid eye meshes.

0.10.0 closes the remaining VRM pose gap: inspection and mapping already declared `head.yaw` / `head.pitch` / `head.roll`, but textured playback ignored glTF skins and rotated the whole asset. The renderer now applies joint weights and inverse-bind matrices, then poses VRM 0.x / VRM 1.0 humanoid head and neck bones from those channels. Assets without a head rig still use the previous whole-model rotation.

0.11.0 closes a VRM expression gap: inspection already declared expressions such as `happy`, but textured playback only applied morph binds. The renderer now applies VRM 0.x `materialValues` `_Color` binds and VRM 1.0 `materialColorBinds` of type `color`, so a material-only expression changes the textured frame. Morph expressions, look-at, skinning, and head pose stay in place.

0.12.0 closes the remaining VRM UV expression gap: inspection already declared those expressions, but textured playback ignored UV binds. The renderer now applies VRM 0.x `materialValues` `_MainTex_ST` binds and VRM 1.0 `textureTransformBinds`, so a UV-only expression changes the textured frame. Morph expressions, material colors, look-at, skinning, and head pose stay in place.

0.13.0 closes the remaining VRM emission expression gap: inspection already declared those expressions, but textured playback ignored emission binds. The renderer now applies VRM 0.x `materialValues` `_EmissionColor` binds and VRM 1.0 `materialColorBinds` of type `emissionColor`, so an emission-only expression lights the textured frame. Morph expressions, material colors, UV transforms, look-at, skinning, and head pose stay in place.

0.14.0 closes the remaining VRM shade expression gap: inspection already declared those expressions, but textured playback ignored shade binds. The renderer now applies VRM 0.x `materialValues` `_ShadeColor` binds and VRM 1.0 `materialColorBinds` of type `shadeColor`, so a shade-only expression changes the shadowed part of the textured frame. Morph expressions, material colors, UV transforms, emission colors, look-at, skinning, and head pose stay in place.

0.15.0 closes the remaining VRM rim expression gap: inspection already declared those expressions, but textured playback ignored rim binds. The renderer now applies VRM 0.x `materialValues` `_RimColor` binds and VRM 1.0 `materialColorBinds` of type `rimColor`, so a rim-only expression lights the silhouette of the textured frame. Default rim is black so existing lighting stays the same. Morph expressions, material colors, UV transforms, emission colors, shade colors, look-at, skinning, and head pose stay in place.

0.16.0 closes the remaining VRM matcap expression gap: inspection already declared those expressions, but textured playback ignored matcap binds. The renderer now applies VRM 0.x `materialValues` `_MatCapColor` binds and VRM 1.0 `materialColorBinds` of type `matcapColor`, then samples a view-space sphere matcap, so a matcap-only expression lights the textured frame. Default matcap is black so existing lighting stays the same. Morph expressions, material colors, UV transforms, emission colors, shade colors, rim colors, look-at, skinning, and head pose stay in place.

0.17.0 closes the remaining VRM outline expression gap: inspection already declared those expressions, but textured playback ignored outline binds. The renderer now applies VRM 0.x `materialValues` `_OutlineColor` binds and VRM 1.0 `materialColorBinds` of type `outlineColor`, then draws an expanded silhouette hull, so an outline-only expression changes the textured frame. Default outline is black so existing lighting stays the same. Morph expressions, material colors, UV transforms, emission colors, shade colors, rim colors, matcap colors, look-at, skinning, and head pose stay in place.

0.18.0 closes the remaining VRM morph normal gap: inspection and mapping already declared morphs such as `A` / `aa` and `happy`, and textured playback already applied morph position deltas, but ignored morph `NORMAL` targets. The renderer now adds those normal deltas before skinning and lighting, so a normal-only morph changes the textured frame. Position morphs, material colors, UV transforms, emission colors, shade colors, rim colors, matcap colors, outline colors, look-at, skinning, and head pose stay in place.

0.19.0 closes the remaining VRM expression control gap: inspection already declared expressions such as `happy`, but textured playback applied every expression weight linearly and let blink, look-at, and mouth stay active at the same time. The renderer now snaps VRM 0.x / VRM 1.0 `isBinary` expressions at 0.5, and applies VRM 1.0 `overrideBlink`, `overrideLookAt`, and `overrideMouth` so a blocking or blending expression can suppress those procedural weights. Morphs, material colors, UV transforms, emission colors, shade colors, rim colors, matcap colors, outline colors, look-at, skinning, and head pose stay in place.

0.20.0 closes the remaining VRM outline width gap: 0.17.0 already drew an outline hull from expression outline colors, but every hull used a constant width. The renderer now reads VRM 0.x `_OutlineWidth` / `_OutlineWidthMode` and VRM 1.0 `outlineWidthFactor` / `outlineWidthMode`, and applies VRM 0.x `_OutlineWidth` material binds, so a wider outline changes the textured frame. Materials that omit a width keep the previous default hull. Morphs, material colors, UV transforms, emission colors, shade colors, rim colors, matcap colors, outline colors, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.21.0 closes the remaining VRM outline width multiply gap: 0.20.0 already expanded the outline hull from a declared width, but every vertex used that width unchanged. The renderer now reads VRM 0.x `_OutlineWidthTexture` and VRM 1.0 `outlineWidthMultiplyTexture`, then multiplies each vertex width by the texture green channel, so a masked outline changes the textured frame. Materials that omit the texture keep the previous unmasked hull. Morphs, material colors, UV transforms, emission colors, shade colors, rim colors, matcap colors, outline colors, outline widths, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.22.0 closes the remaining VRM shade multiply gap: 0.14.0 already mixed shadowed pixels toward the declared shade color, but every pixel used that color unchanged. The renderer now reads VRM 0.x `_ShadeTexture` and VRM 1.0 `shadeMultiplyTexture`, then multiplies the shade color by the texture, so a shaded multiply map changes the textured frame. Materials that omit the texture keep the previous untextured shade. Morphs, material colors, UV transforms, emission colors, shade colors, rim colors, matcap colors, outline colors, outline widths, outline width multiply textures, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.23.0 closes the remaining VRM rim multiply gap: 0.15.0 already lit silhouette pixels with the declared rim color, but every pixel used that color unchanged. The renderer now reads VRM 0.x `_RimTexture` and VRM 1.0 `rimMultiplyTexture`, then multiplies the rim color by the texture, so a rim multiply map changes the textured frame. Materials that omit the texture keep the previous untextured rim. Morphs, material colors, UV transforms, emission colors, shade colors, shade multiply textures, rim colors, matcap colors, outline colors, outline widths, outline width multiply textures, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.24.0 closes the remaining VRM matcap texture gap: 0.16.0 already lit the textured frame with the declared matcap color and a procedural sphere sample, but every pixel ignored the assigned matcap map. The renderer now reads VRM 0.x `_SphereAdd` and VRM 1.0 `matcapTexture`, then samples that texture with view-space normals, so a matcap map changes the textured frame. Materials that omit the texture keep the previous procedural sphere matcap. Morphs, material colors, UV transforms, emission colors, shade colors, shade multiply textures, rim colors, rim multiply textures, matcap colors, outline colors, outline widths, outline width multiply textures, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.25.0 closes the remaining VRM emission multiply gap: 0.13.0 already lit the textured frame with the declared emission color, but every pixel used that color unchanged. The renderer now reads VRM 0.x `_EmissionMap` and glTF / VRM 1.0 `emissiveTexture`, then multiplies the emission color by the texture, so an emission multiply map changes the textured frame. Materials that omit the texture keep the previous untextured emission. Morphs, material colors, UV transforms, emission colors, shade colors, shade multiply textures, rim colors, rim multiply textures, matcap colors, matcap textures, outline colors, outline widths, outline width multiply textures, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.26.0 closes the remaining VRM UV animation gap: textured playback already sampled albedo, shade, rim, emission, and outline-width maps, but every sample used a static UV. The renderer now reads VRM 0.x `_UvAnimScrollX` / `_UvAnimScrollY` / `_UvAnimRotation` / `_UvAnimMaskTexture` and VRM 1.0 `uvAnimationScrollXSpeedFactor` / `uvAnimationScrollYSpeedFactor` / `uvAnimationRotationSpeedFactor` / `uvAnimationMaskTexture`, then scrolls or rotates those UVs over time. Materials that omit the animation keep the previous static UVs. Matcap sampling stays on view-space normals. Morphs, material colors, UV transforms, emission colors, emission multiply textures, shade colors, shade multiply textures, rim colors, rim multiply textures, matcap colors, matcap textures, outline colors, outline widths, outline width multiply textures, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.27.0 closes the remaining VRM MToon shading shift/toony gap: 0.14.0 already mixed shadowed pixels toward the declared shade color, but every pixel used a fixed lambert ramp. The renderer now reads VRM 0.x `_ShadeShift` / `_ShadeToony` and VRM 1.0 `shadingShiftFactor` / `shadingToonyFactor`, converts VRM 0.x values with the UniVRM migrator, and applies the MToon linearstep ramp. Materials that omit shift and toony keep the previous lambert lighting. Morphs, material colors, UV transforms, UV animation, emission colors, emission multiply textures, shade colors, shade multiply textures, rim colors, rim multiply textures, matcap colors, matcap textures, outline colors, outline widths, outline width multiply textures, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.28.0 closes the remaining VRM shading mix texture gap: 0.27.0 already applied MToon shift and toony, but every pixel used that lighting unchanged. The renderer now reads VRM 0.x `_ShadingGradeTexture` / `_ShadingGradeRate` and applies the UniVRM shading-grade formula before the 0.x lit/shade ramp. It also reads VRM 1.0 `shadingShiftTexture` / `shadingShiftTexture.scale`, samples that map in linear space, and adds the red channel times that scale to the shading shift. Materials that omit these maps keep the previous lighting. Morphs, material colors, UV transforms, UV animation, emission colors, emission multiply textures, shade colors, shade multiply textures, rim colors, rim multiply textures, matcap colors, matcap textures, outline colors, outline widths, outline width multiply textures, MToon shading shift/toony, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

0.29.0 closes the remaining VRM rim fresnel/lift gap: 0.15.0 already lit silhouette pixels with the declared rim color, but every pixel used a fixed fresnel power of 2. The renderer now reads VRM 0.x `_RimFresnelPower` / `_RimLift` and VRM 1.0 `parametricRimFresnelPowerFactor` / `parametricRimLiftFactor`, then applies `pow(saturate(1 - dot(N, V) + lift), fresnel)`. Materials that omit these factors keep the previous power-2 rim. VRM 0.x expressions can bind `_RimFresnelPower` / `_RimLift`. Morphs, material colors, UV transforms, UV animation, emission colors, emission multiply textures, shade colors, shade multiply textures, rim colors, rim multiply textures, matcap colors, matcap textures, outline colors, outline widths, outline width multiply textures, MToon shading shift/toony, shading grade textures, shading shift textures, binary expressions, expression overrides, look-at, skinning, and head pose stay in place.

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
- Live2D Cubism Core stays outside this repository because it is separately licensed and not redistributable
- Repository license: [Apache-2.0](../LICENSE)
