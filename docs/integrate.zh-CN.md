# 接入指南

宿主只发送 UPAP 消息，不发送 `ParamAngleX`、`Blink_L` 或其他原生名称。

## 会话

1. 连接 `ws://127.0.0.1:18765/upap/v1`
2. 发送 `hello`，声明 `source` 为 `manual`、`ai` 或 `tracking`
3. 按 `welcome.capabilities` 调用动作和通道。动作带有 `title`、`description`、`aliases` 和 `intent`，通道带有 `description`
4. 若收到 `puppet.changed`，重新读取能力，不要沿用上一形象的动作名
5. 结束时发送 `bye`，或直接断开

同一 puppet 可以同时连接多个 controller。手动层高于 AI，AI 高于追踪。

若能力清单声明了 `mutexGroups`，同一请求不要同时写入同一组的两个通道。较新的同层写入会释放同组其他通道。

## 最小控制

```json
{ "v": 1, "id": "1", "type": "action.play", "payload": { "action": "nod", "interrupt": true } }
{ "v": 1, "id": "2", "type": "speech.set", "payload": { "listening": true, "speaking": true, "mouthOpen": 0.6 } }
{ "v": 1, "id": "3", "type": "channel.stream", "payload": { "values": { "gaze.x": 0.2 }, "seq": 1, "clockMs": 16 } }
{ "v": 1, "id": "4", "type": "interrupt", "payload": { "scope": "all" } }
```

派生动作提交已声明通道的时间轴，由运行时插值。宿主不必逐帧送样。`derive.allowed` 为 false 时不要提交时间轴。`localMotion` 列出的眨眼和呼吸由形象自己完成。`streamAck` 为 `none` 时，成功的流样本不必等待逐帧 `ok`。

## 适配器

- Live2D：默认映射见 `adapters/live2d/mapping.default.json`。可用 `--live2d` 读取 `model3.json` / `cdi3.json`。
- VRM：默认映射见 `adapters/vrm/mapping.default.json`。可用 `--vrm` 读取 `.vrm` 或 GLB，检查 VRM 0.x / VRM 1.0 能力并加载贴图网格。带皮肤的资产会按关节权重变形。`head.yaw` / `head.pitch` / `head.roll` 会驱动 humanoid 头骨和颈骨。`gaze.x` / `gaze.y` 会驱动 `LookLeft`/`lookLeft` 等视线形状；没有这些形状时，会旋转 humanoid 眼骨上的网格。表情若只绑定材质颜色，贴图回放会应用 VRM 0.x `materialValues` 与 VRM 1.0 `materialColorBinds`。表情若只绑定 UV 变换，贴图回放会应用 VRM 0.x `_MainTex_ST` 与 VRM 1.0 `textureTransformBinds`。表情若只绑定发光色，贴图回放会应用 VRM 0.x `_EmissionColor` 与 VRM 1.0 `materialColorBinds` 的 `emissionColor`。表情若只绑定阴影色，贴图回放会应用 VRM 0.x `_ShadeColor` 与 VRM 1.0 `materialColorBinds` 的 `shadeColor`。表情若只绑定边缘光色，贴图回放会应用 VRM 0.x `_RimColor` 与 VRM 1.0 `materialColorBinds` 的 `rimColor`。表情若只绑定 matcap 色，贴图回放会应用 VRM 0.x `_MatCapColor` 与 VRM 1.0 `materialColorBinds` 的 `matcapColor`，并按视线空间法线做球面采样。表情若只绑定描边色，贴图回放会应用 VRM 0.x `_OutlineColor` 与 VRM 1.0 `materialColorBinds` 的 `outlineColor`，并沿轮廓画出描边。材质若声明 VRM 0.x `_OutlineWidth` / `_OutlineWidthMode` 或 VRM 1.0 `outlineWidthFactor` / `outlineWidthMode`，描边会按该宽度扩张；VRM 0.x 表情也可以绑定 `_OutlineWidth`。材质若声明 VRM 0.x `_OutlineWidthTexture` 或 VRM 1.0 `outlineWidthMultiplyTexture`，描边宽度会再乘上该贴图的绿色通道。材质若声明 VRM 0.x `_ShadeTexture` 或 VRM 1.0 `shadeMultiplyTexture`，阴影色会再乘上该贴图。材质若声明 VRM 0.x `_RimTexture` 或 VRM 1.0 `rimMultiplyTexture`，边缘光色会再乘上该贴图。材质若声明 VRM 0.x `_SphereAdd` 或 VRM 1.0 `matcapTexture`，matcap 会按视线空间法线采样该贴图。材质若声明 VRM 0.x `_EmissionMap` 或 glTF / VRM 1.0 `emissiveTexture`，发光色会再乘上该贴图。材质若声明 VRM 0.x `_UvAnimScrollX` / `_UvAnimScrollY` / `_UvAnimRotation` 或 VRM 1.0 `uvAnimationScrollXSpeedFactor` / `uvAnimationScrollYSpeedFactor` / `uvAnimationRotationSpeedFactor`，贴图会按时间滚动或旋转；`_UvAnimMaskTexture` 与 `uvAnimationMaskTexture` 会遮罩该动画。材质若声明 VRM 0.x `_ShadeShift` / `_ShadeToony` 或 VRM 1.0 `shadingShiftFactor` / `shadingToonyFactor`，贴图明暗过渡会按 MToon 的 linearstep 计算；VRM 0.x 表情也可以绑定 `_ShadeShift` / `_ShadeToony`。未声明这两项的材质仍使用原来的 lambert 光照。材质若声明 VRM 0.x `_ShadingGradeTexture` / `_ShadingGradeRate`，会按 UniVRM 公式用该贴图红色通道压暗光照。材质若声明 VRM 1.0 `shadingShiftTexture`，着色偏移会再加上该贴图红色通道乘以 `shadingShiftTexture.scale`。材质若声明 VRM 0.x `_RimFresnelPower` / `_RimLift` 或 VRM 1.0 `parametricRimFresnelPowerFactor` / `parametricRimLiftFactor`，边缘光会按该 fresnel 与 lift 计算轮廓形状；VRM 0.x 表情也可以绑定 `_RimFresnelPower` / `_RimLift`。未声明这两项的材质仍使用原来的指数 2 边缘光。材质若声明 VRM 0.x `_RimLightingMix`，边缘光会按 `lerp(1, lighting, mix)` 混入当前光照因子；未声明 `_RimLightingMix` 的 VRM 0.x 材质仍把边缘光按原来的自发光方式叠加。VRM 0.x 表情也可以绑定 `_RimLightingMix`。VRM 1.0 使用 `rimLightingMixFactor`，未声明时规范默认值为 1.0。VRM 1.0 会把 matcap 与 parametric rim 相加，再乘边缘光贴图和同一套 lighting mix。VRM 0.x 的 matcap 仍独立叠加，不乘 `_RimTexture` 或 `_RimLightingMix`。材质若声明 VRM 0.x `_OutlineLightingMix`，描边会按 `lerp(1, surfaceShading, mix)` 乘上已着色的表面色，且不混入 rim、matcap 或 emission；未声明 `_OutlineLightingMix` 的 VRM 0.x 材质仍把描边按原来的未混合方式画出。VRM 0.x 表情也可以绑定 `_OutlineLightingMix`。VRM 1.0 使用 `outlineLightingMixFactor`，未声明时规范默认值为 1.0，并把 lighting、emission 与 rim 计入表面着色结果。材质若声明 VRM 0.x `_IndirectLightIntensity`，会按 `giEqualization = 1 - intensity` 把半球 GI 均衡后乘上底色再叠加；未声明该项的 VRM 0.x 材质仍不加 GI。VRM 0.x 表情也可以绑定 `_IndirectLightIntensity`。VRM 1.0 使用 `giEqualizationFactor`，未声明时规范默认值为 0.9。材质若声明 VRM 0.x `_BumpMap` 或 glTF / VRM 1.0 `normalTexture`，贴图回放会按切线空间扰动着色法线；`_BumpScale` 与 `normalTexture.scale` 控制强度，未声明贴图时仍使用几何法线。VRM 0.x 表情也可以绑定 `_BumpScale`。贴图回放会按当前网格生成方向光阴影图。材质若声明 VRM 0.x `_ReceiveShadowRate`，会按 UniVRM 公式 `shadowAttenuation * lerp(1, shadowAttenuation, rate)` 在 shading grade 和 toon 斜坡之前乘到光照强度上；未声明该项的 VRM 0.x 材质仍保持原光照。VRM 0.x 表情也可以绑定 `_ReceiveShadowRate`。材质若声明 VRM 0.x `_ReceiveShadowTexture`，接收阴影率会再乘上该贴图的红色通道；未声明该贴图的材质仍使用原来的未贴图接收阴影。`VRMC_materials_mtoon` 1.0 没有接收阴影材质字段，VRM 1.0 MToon 回放把接收投射阴影作为渲染器行为，并忽略残留的接收阴影贴图键。材质若声明 VRM 0.x `_LightColorAttenuation`，贴图回放会按 UniVRM 公式 `lerp(color, max(EPSILON_FP16, max(r, g, b)), attenuation)` 衰减光源颜色并作用到 GI；未声明该项的材质仍保持原光照。VRM 0.x 表情也可以绑定 `_LightColorAttenuation`。`VRMC_materials_mtoon` 1.0 没有光色衰减字段，VRM 1.0 回放会忽略残留键。材质若声明 VRM 0.x `_OutlineScaledMaxDistance`，屏幕坐标描边会按 UniVRM 公式用 `min(depth, maxDistance) / depth` 缩小远处描边；未声明该项的材质仍保持原来的屏幕描边宽度。世界坐标描边忽略该值。VRM 0.x 表情也可以绑定 `_OutlineScaledMaxDistance`。`VRMC_materials_mtoon` 1.0 没有描边最大距离字段，VRM 1.0 回放会忽略残留键。材质若声明 VRM 0.x `_OutlineColorMode`，FixedColor 会让描边保持未混合，MixedLighting 会按 `_OutlineLightingMix` 混入表面着色；未声明混合时使用默认值 1.0。未声明 `_OutlineColorMode` 的材质仍使用原来的描边光照。VRM 0.x 表情也可以绑定 `_OutlineColorMode`。`VRMC_materials_mtoon` 1.0 没有描边颜色模式字段，VRM 1.0 回放会忽略残留键。材质若声明 VRM 0.x `_CullMode`，Off 绘制双面，Front 剔除正面，Back 剔除背面；描边外壳保持原绕序，因此 Off/Back 仍保留朝向相机的描边。未声明 `_CullMode` 的材质仍使用原来的双面绘制。VRM 0.x 表情也可以绑定 `_CullMode`。`VRMC_materials_mtoon` 1.0 没有裁剪模式字段，VRM 1.0 回放会忽略残留键；`doubleSided` 对应 Cull Off。材质若把 VRM 0.x `_BlendMode` 设为 Cutout，底色 alpha 低于 `_Cutoff` 的片段会被丢弃；未声明 `_Cutoff` 时默认 0.5。未使用 Cutout 的材质仍使用原来的绘制。VRM 0.x 表情也可以绑定 `_Cutoff`。VRM 1.0 在 glTF `alphaMode` 为 `MASK` 时使用 `alphaCutoff`，未声明时默认 0.5；残留的 MToon `cutoff` 键会被忽略。材质若把 VRM 0.x `_BlendMode` 设为 Transparent 或 TransparentWithZWrite，贴图回放会按底色 alpha 做透明混合；Transparent 不写深度，TransparentWithZWrite 仍写深度。未使用 Transparent 的材质仍使用原来的绘制。VRM 0.x 表情也可以绑定 `_BlendMode`。VRM 1.0 在 glTF `alphaMode` 为 `BLEND` 时混合，`transparentWithZWrite` 对应写深度的透明；残留的 MToon `blendMode` 键会被忽略。材质若声明 VRM 0.x `renderQueue` 或 VRM 1.0 `renderQueueOffsetNumber`，同一透明通道内会按该队列从低到高绘制；未声明的材质仍保持原来的绘制顺序。VRM 1.0 的偏移只在 `BLEND` 时生效：写深度透明限制在 0 到 9，不写深度透明限制在 -9 到 0；OPAQUE 与 MASK 保持 0。MASK 使用 Cutout 默认队列 2450。残留的 `renderQueue` 键会被忽略。模型若声明 VRM 0.x 或 VRM 1.0 的 firstPerson 网格标注，默认第三人称视图会隐藏 FirstPersonOnly 网格；`--first-person` 会隐藏 ThirdPersonOnly 网格，并按 Auto 去掉绑在第一人称骨骼及其子孙上的三角形。未声明标注的网格按 Auto 处理。模型若声明 VRM 0.x `secondaryAnimation` 或 VRM 1.0 `VRMC_springBone`，贴图回放会按刚度、阻力、重力和碰撞体模拟弹簧骨，并旋转对应关节。VRM 1.0 的末关节只作为前一关节的 Tail，不单独旋转。未声明弹簧骨的模型仍保持原来的静止姿态。VRM 1.0 残留的 `secondaryAnimation` 键会被忽略。模型若声明 VRM 1.0 `VRMC_node_constraint`，贴图回放会求解 rotation、roll 与 aim 约束；未声明则保持原来的姿态。VRM 0.x 残留的节点约束键会被忽略。模型若声明 VRM 0.x `lookAtTypeName` 与角度映射，或 VRM 1.0 `lookAt.type` 与 range map，贴图回放会按该类型和映射驱动视线表情或眼骨；未声明则保持原来的线性权重和 10 度转眼。贴图若声明 glTF `samplers` 的 `wrapS` / `wrapT` / `magFilter` / `minFilter`，Repeat、ClampToEdge 和 MirroredRepeat 会改变 `[0,1]` 之外的 UV 如何落到贴图上，Nearest 与 Linear 会改变相邻纹素如何混合。带 mipmap 的 `minFilter` 使用对应的 nearest 或 linear，因为回放不生成 mipmap。未声明 sampler 的贴图仍使用原来的采样。材质若声明 VRM 0.x Unlit 着色器或 glTF / VRM 1.0 `KHR_materials_unlit`，贴图回放会直接输出底色并跳过光照；未声明 unlit 的材质仍使用原来的光照。网格若声明 glTF `COLOR_0`，贴图回放会把顶点色乘到材质底色上；VEC3 的 alpha 视为 1。未声明 COLOR_0 的网格仍使用原来的白色顶点色。COLOR_1 会被忽略。材质若声明 glTF `occlusionTexture`，贴图回放会采样红色通道，并按 `1 + strength * (occlusion.r - 1)` 乘到 GI 上；未声明 strength 时默认 1。未声明该贴图的材质仍使用原来的 GI。unlit 材质会跳过遮蔽。VRM 0.x 残留的 `_OcclusionMap` 与 VRM 1.0 残留的 MToon occlusion 键会被忽略。材质若声明 glTF `metallicRoughnessTexture`，贴图回放会按 `metallicFactor * B` 与 `roughnessFactor * G` 加上高光；未声明 factor 时默认 1。粗糙度为 1 时高光为 0。未声明该贴图的材质仍使用原来的光照。unlit 材质会跳过高光。VRM 0.x 残留的 `_MetallicGlossMap` 与 VRM 1.0 残留的 MToon metallic 键会被忽略。`--first-person` 会把相机放到第一人称骨骼加偏移的位置：VRM 0.x 使用 `firstPersonBoneOffset` 并转换为 `(x, y, -z)`，沿 -Z 观看；VRM 1.0 使用 `lookAt.offsetFromHeadBone`，沿 +Z 观看。未声明时默认 `[0, 0.06, 0]`。没有第一人称骨骼的模型仍使用原来的第三人称相机。morph 若带 `NORMAL` 目标，贴图回放会在光照前应用这些法线增量。`isBinary` 表情会在超过 0.5 时视为 1，否则视为 0。VRM 1.0 的 `overrideBlink` / `overrideLookAt` / `overrideMouth` 会在表情生效时压低眨眼、视线和口型。
- 第三方后端：使用 `sdk/adapter` 的 `Mapping`、`face_capabilities` 和 `MappedPuppet`。
- 自定义映射：`--mapping path/to/mapping.json`

Cubism Core 需按 Live2D 许可自行下载，仓库不打包。适配器暴露 `native_snapshot()`、`CubismSink` 和 `CubismSnapshot`。桌宠宿主可用 `--window` 打开原生窗口：无模型文件时走软件头模，提供 `--vrm` 时用 wgpu 绘制贴图资产，提供 `--live2d` 与 `--cubism-core` 时加载 moc3 并绘制 Live2D 贴图。检查器通过 `/frame.png` 显示同一帧。未提供 Core 时，可用 `--cubism-out` 写出给外部 Cubism 进程轮询的 JSON。

## SDK

- Rust：`sdk/rust`
- TypeScript：`sdk/ts/upap.ts`
- 适配器：`sdk/adapter`
- 调试器：`cargo run -p upap --bin upap-debug`

`upap_sdk::capability_tools` 会把能力清单转成给宿主或大模型用的工具描述。这不是官方 MCP 绑定。
