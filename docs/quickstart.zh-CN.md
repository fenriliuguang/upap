# 快速开始

## 测试

```bash
cargo test --workspace
```

## 用同一套宿主逻辑切换后端

```bash
cargo run -p upap-desktop-pet -- --backend live2d --demo
cargo run -p upap-desktop-pet -- --backend vrm --demo
```

两次运行使用同一段控制代码：说话、微笑、点头、侧头眨眼、打断。宿主不发送 `ParamAngleX` 或 `Blink_L`。

## 打开检查器

```bash
cargo run -p upap-desktop-pet -- --backend live2d --serve-only
```

打开原生窗口：

```bash
cargo run -p upap-desktop-pet -- --backend live2d --window
cargo run -p upap-desktop-pet -- --backend vrm --window
```

窗口读取适配器的原生快照。未提供模型文件时，软件渲染器画出当前头部、眼睛和口型。提供 `--vrm avatar.vrm` 时，宿主加载网格和贴图，按 blendshape 变形，并用 wgpu 绘制。加上 `--first-person` 时，宿主按 VRM firstPerson 网格标注隐藏第三人称专用网格，并把相机放到第一人称骨骼加偏移的位置。VRM 0.x 读取 `firstPersonBoneOffset` 并按 `(x, y, -z)` 转到 glTF 坐标，第一人称沿 -Z 观看。VRM 1.0 读取 `lookAt.offsetFromHeadBone`，第一人称沿 +Z 观看。未声明时默认 `[0, 0.06, 0]`。模型若声明 VRM 0.x `secondaryAnimation` 或 VRM 1.0 `VRMC_springBone`，贴图回放会模拟弹簧骨；未声明则保持静止姿态。VRM 1.0 若声明 `VRMC_node_constraint`，贴图回放会求解 rotation、roll 与 aim 约束。模型若声明 VRM 0.x 视线角度映射或 VRM 1.0 `lookAt` range map，视线会按该映射驱动表情权重或眼骨旋转。贴图若声明 glTF `samplers` 的 `wrapS` / `wrapT` / `magFilter` / `minFilter`，贴图采样会按该包裹与过滤改变；未声明 sampler 的贴图仍使用原来的采样。材质若声明 VRM 0.x Unlit 着色器或 glTF / VRM 1.0 `KHR_materials_unlit`，贴图回放会直接输出底色，跳过光照。网格若声明 glTF `COLOR_0`，贴图回放会把顶点色乘到底色上；未声明 COLOR_0 的网格仍使用原来的白色顶点色。材质若声明 glTF `occlusionTexture`，贴图回放会按红色通道和 `strength` 压暗 GI；未声明该贴图的材质仍使用原来的 GI。材质若声明 glTF `metallicRoughnessTexture`，或只声明 `metallicFactor` / `roughnessFactor`，贴图回放会按金属度和粗糙度加上高光；缺失贴图时采样值视为 1。既未声明贴图也未声明 factor 的材质仍使用原来的光照。材质若声明 glTF `KHR_texture_transform`，贴图回放会按 offset、rotation 与 scale 变换对应 UV。材质若声明 `textureInfo.texCoord` 为 1，该贴图会采样 TEXCOORD_1。材质若声明 `textureInfo.texCoord` 为 2，该贴图会采样 TEXCOORD_2。材质若声明 `textureInfo.texCoord` 为 3，该贴图会采样 TEXCOORD_3。材质若声明 `textureInfo.texCoord` 为 4，该贴图会采样 TEXCOORD_4。材质若声明 `textureInfo.texCoord` 为 5，该贴图会采样 TEXCOORD_5。材质若声明 `textureInfo.texCoord` 为 6，该贴图会采样 TEXCOORD_6。材质若声明 `textureInfo.texCoord` 为 7，该贴图会采样 TEXCOORD_7。材质若声明 `textureInfo.texCoord` 为 8，该贴图会采样 TEXCOORD_8。材质若声明 `textureInfo.texCoord` 为 9，该贴图会采样 TEXCOORD_9。材质若声明 `textureInfo.texCoord` 为 10，该贴图会采样 TEXCOORD_10。材质若声明 `textureInfo.texCoord` 为 11，该贴图会采样 TEXCOORD_11。材质若声明 `textureInfo.texCoord` 为 12，该贴图会采样 TEXCOORD_12。材质若声明 `textureInfo.texCoord` 为 13，该贴图会采样 TEXCOORD_13。材质若声明 `textureInfo.texCoord` 为 14，该贴图会采样 TEXCOORD_14。材质若声明 `textureInfo.texCoord` 为 15，该贴图会采样 TEXCOORD_15。未声明 `texCoord` 的贴图仍使用 TEXCOORD_0。提供 `--live2d` 和你自行下载的 `--cubism-core` 时，宿主通过 Cubism Core 加载 moc3 并绘制贴图模型。浏览器检查器显示同一帧。按 Esc 关闭。

另开一个终端可以启动调试器：

```bash
cargo run -p upap --bin upap-debug
```

浏览器访问 `http://127.0.0.1:18766/`，先连接，再点头、摇头、表情、说话、边听边说、附和、视线、侧头眨眼、停止动作和打断。检查器会显示事件和动作语义。点“切换演示皮肤”会更换 Live2D / VRM 演示形象并发出 `puppet.changed`。断开后形象回到 idle。

协议地址：`ws://127.0.0.1:18765/upap/v1`

## 加载真实模型描述

```bash
cargo run -p upap-desktop-pet -- --backend live2d --live2d /path/to/model --serve-only
cargo run -p upap-desktop-pet -- --backend vrm --vrm /path/to/avatar.vrm --serve-only
cargo run -p upap-desktop-pet -- --backend vrm --vrm /path/to/avatar.vrm --window
cargo run -p upap-desktop-pet -- --backend live2d --live2d /path/to/model --cubism-core /path/to/libLive2DCubismCore.so --window
```

Live2D 会读取 `model3.json` 和可选的 `cdi3.json`，据此判断是否支持单眼眨眼。Cubism Core 需按 Live2D 许可自行下载，仓库不打包。可用 `--cubism-core` 或环境变量 `UPAP_CUBISM_CORE` 指向该库。未提供 Core 时，仍可用 `--cubism-out path.json` 把当前 Cubism 参数和表情写成 sidecar，供外部运行时轮询。

VRM 会读取 `.vrm` / GLB 的网格、贴图、皮肤和 morph target。VRM 0.x 使用 blendshape 组，VRM 1.0 使用 `VRMC_vrm` 表情；`A` 与 `aa`、`Blink_L` 与 `blinkLeft`、`LookRight` 与 `lookRight` 会对应到同一套 UPAP 通道。说话、眨眼、表情、视线和转头通过适配器写出的原生名称驱动模型变形；有 humanoid 头骨时，转头作用在头颈骨骼上。只改材质颜色的表情会按 VRM 0.x `materialValues` 或 VRM 1.0 `materialColorBinds` 改变贴图颜色。只改 UV 的表情会按 VRM 0.x `_MainTex_ST` 或 VRM 1.0 `textureTransformBinds` 移动贴图采样。只改发光色的表情会按 VRM 0.x `_EmissionColor` 或 VRM 1.0 `emissionColor` 点亮贴图画面。只改阴影色的表情会按 VRM 0.x `_ShadeColor` 或 VRM 1.0 `shadeColor` 改变贴图暗部颜色。只改边缘光色的表情会按 VRM 0.x `_RimColor` 或 VRM 1.0 `rimColor` 点亮贴图轮廓。只改 matcap 色的表情会按 VRM 0.x `_MatCapColor` 或 VRM 1.0 `matcapColor` 用球面采样点亮贴图画面。只改描边色的表情会按 VRM 0.x `_OutlineColor` 或 VRM 1.0 `outlineColor` 沿轮廓画出描边。材质若声明 VRM 0.x `_OutlineWidth` / `_OutlineWidthMode` 或 VRM 1.0 `outlineWidthFactor` / `outlineWidthMode`，描边会按该宽度扩张；VRM 0.x 表情也可以绑定 `_OutlineWidth`。材质若声明 VRM 0.x `_OutlineWidthTexture` 或 VRM 1.0 `outlineWidthMultiplyTexture`，描边宽度会再乘上该贴图的绿色通道。材质若声明 VRM 0.x `_ShadeTexture` 或 VRM 1.0 `shadeMultiplyTexture`，阴影色会再乘上该贴图。材质若声明 VRM 0.x `_RimTexture` 或 VRM 1.0 `rimMultiplyTexture`，边缘光色会再乘上该贴图。材质若声明 VRM 0.x `_SphereAdd` 或 VRM 1.0 `matcapTexture`，matcap 会按视线空间法线采样该贴图。材质若声明 VRM 0.x `_EmissionMap` 或 glTF / VRM 1.0 `emissiveTexture`，发光色会再乘上该贴图。材质若声明 VRM 0.x `_UvAnimScrollX` / `_UvAnimScrollY` / `_UvAnimRotation` 或 VRM 1.0 `uvAnimationScrollXSpeedFactor` / `uvAnimationScrollYSpeedFactor` / `uvAnimationRotationSpeedFactor`，贴图会按时间滚动或旋转；`_UvAnimMaskTexture` 与 `uvAnimationMaskTexture` 会遮罩该动画。材质若声明 VRM 0.x `_ShadeShift` / `_ShadeToony` 或 VRM 1.0 `shadingShiftFactor` / `shadingToonyFactor`，贴图明暗过渡会按 MToon 的 linearstep 计算；VRM 0.x 表情也可以绑定 `_ShadeShift` / `_ShadeToony`。未声明这两项的材质仍使用原来的 lambert 光照。材质若声明 VRM 0.x `_ShadingGradeTexture` / `_ShadingGradeRate`，会按 UniVRM 公式用该贴图红色通道压暗光照。材质若声明 VRM 1.0 `shadingShiftTexture`，着色偏移会再加上该贴图红色通道乘以 `shadingShiftTexture.scale`。材质若声明 VRM 0.x `_RimFresnelPower` / `_RimLift` 或 VRM 1.0 `parametricRimFresnelPowerFactor` / `parametricRimLiftFactor`，边缘光会按该 fresnel 与 lift 计算轮廓形状；VRM 0.x 表情也可以绑定 `_RimFresnelPower` / `_RimLift`。未声明这两项的材质仍使用原来的指数 2 边缘光。材质若声明 VRM 0.x `_RimLightingMix`，边缘光会按 `lerp(1, lighting, mix)` 混入当前光照因子；未声明 `_RimLightingMix` 的 VRM 0.x 材质仍把边缘光按原来的自发光方式叠加。VRM 0.x 表情也可以绑定 `_RimLightingMix`。VRM 1.0 使用 `rimLightingMixFactor`，未声明时规范默认值为 1.0。VRM 1.0 会把 matcap 与 parametric rim 相加，再乘边缘光贴图和同一套 lighting mix。VRM 0.x 的 matcap 仍独立叠加，不乘 `_RimTexture` 或 `_RimLightingMix`。材质若声明 VRM 0.x `_OutlineLightingMix`，描边会按 `lerp(1, surfaceShading, mix)` 乘上已着色的表面色，且不混入 rim、matcap 或 emission；未声明 `_OutlineLightingMix` 的 VRM 0.x 材质仍把描边按原来的未混合方式画出。VRM 0.x 表情也可以绑定 `_OutlineLightingMix`。VRM 1.0 使用 `outlineLightingMixFactor`，未声明时规范默认值为 1.0，并把 lighting、emission 与 rim 计入表面着色结果。材质若声明 VRM 0.x `_IndirectLightIntensity`，会按 `giEqualization = 1 - intensity` 把半球 GI 均衡后乘上底色再叠加；未声明该项的 VRM 0.x 材质仍不加 GI。VRM 0.x 表情也可以绑定 `_IndirectLightIntensity`。VRM 1.0 使用 `giEqualizationFactor`，未声明时规范默认值为 0.9。材质若声明 VRM 0.x `_BumpMap` 或 glTF / VRM 1.0 `normalTexture`，贴图回放会按切线空间扰动着色法线；`_BumpScale` 与 `normalTexture.scale` 控制强度，未声明贴图时仍使用几何法线。VRM 0.x 表情也可以绑定 `_BumpScale`。贴图回放会按当前网格生成方向光阴影图。材质若声明 VRM 0.x `_ReceiveShadowRate`，会按 UniVRM 公式 `shadowAttenuation * lerp(1, shadowAttenuation, rate)` 在 shading grade 和 toon 斜坡之前乘到光照强度上；未声明该项的 VRM 0.x 材质仍保持原光照。VRM 0.x 表情也可以绑定 `_ReceiveShadowRate`。材质若声明 VRM 0.x `_ReceiveShadowTexture`，接收阴影率会再乘上该贴图的红色通道；未声明该贴图的材质仍使用原来的未贴图接收阴影。`VRMC_materials_mtoon` 1.0 没有接收阴影材质字段，VRM 1.0 MToon 回放把接收投射阴影作为渲染器行为，并忽略残留的接收阴影贴图键。材质若声明 VRM 0.x `_LightColorAttenuation`，贴图回放会按 UniVRM 公式 `lerp(color, max(EPSILON_FP16, max(r, g, b)), attenuation)` 衰减光源颜色并作用到 GI；未声明该项的材质仍保持原光照。VRM 0.x 表情也可以绑定 `_LightColorAttenuation`。`VRMC_materials_mtoon` 1.0 没有光色衰减字段，VRM 1.0 回放会忽略残留键。材质若声明 VRM 0.x `_OutlineScaledMaxDistance`，屏幕坐标描边会按 UniVRM 公式用 `min(depth, maxDistance) / depth` 缩小远处描边；未声明该项的材质仍保持原来的屏幕描边宽度。世界坐标描边忽略该值。VRM 0.x 表情也可以绑定 `_OutlineScaledMaxDistance`。`VRMC_materials_mtoon` 1.0 没有描边最大距离字段，VRM 1.0 回放会忽略残留键。材质若声明 VRM 0.x `_OutlineColorMode`，FixedColor 会让描边保持未混合，MixedLighting 会按 `_OutlineLightingMix` 混入表面着色；未声明混合时使用默认值 1.0。未声明 `_OutlineColorMode` 的材质仍使用原来的描边光照。VRM 0.x 表情也可以绑定 `_OutlineColorMode`。`VRMC_materials_mtoon` 1.0 没有描边颜色模式字段，VRM 1.0 回放会忽略残留键。材质若声明 VRM 0.x `_CullMode`，Off 绘制双面，Front 剔除正面，Back 剔除背面；描边外壳保持原绕序，因此 Off/Back 仍保留朝向相机的描边。未声明 `_CullMode` 的材质仍使用原来的双面绘制。VRM 0.x 表情也可以绑定 `_CullMode`。`VRMC_materials_mtoon` 1.0 没有裁剪模式字段，VRM 1.0 回放会忽略残留键；`doubleSided` 对应 Cull Off。材质若把 VRM 0.x `_BlendMode` 设为 Cutout，底色 alpha 低于 `_Cutoff` 的片段会被丢弃；未声明 `_Cutoff` 时默认 0.5。未使用 Cutout 的材质仍使用原来的绘制。VRM 0.x 表情也可以绑定 `_Cutoff`。VRM 1.0 在 glTF `alphaMode` 为 `MASK` 时使用 `alphaCutoff`，未声明时默认 0.5；残留的 MToon `cutoff` 键会被忽略。材质若把 VRM 0.x `_BlendMode` 设为 Transparent 或 TransparentWithZWrite，贴图回放会按底色 alpha 做透明混合；Transparent 不写深度，TransparentWithZWrite 仍写深度。未使用 Transparent 的材质仍使用原来的绘制。VRM 0.x 表情也可以绑定 `_BlendMode`。VRM 1.0 在 glTF `alphaMode` 为 `BLEND` 时混合，`transparentWithZWrite` 对应写深度的透明；残留的 MToon `blendMode` 键会被忽略。材质若声明 VRM 0.x `renderQueue` 或 VRM 1.0 `renderQueueOffsetNumber`，同一透明通道内会按该队列从低到高绘制；未声明的材质仍保持原来的绘制顺序。VRM 1.0 的偏移只在 `BLEND` 时生效：写深度透明限制在 0 到 9，不写深度透明限制在 -9 到 0；OPAQUE 与 MASK 保持 0。MASK 使用 Cutout 默认队列 2450。残留的 `renderQueue` 键会被忽略。模型若声明 VRM 0.x `secondaryAnimation` 或 VRM 1.0 `VRMC_springBone`，贴图回放会模拟弹簧骨；未声明则保持静止姿态。VRM 1.0 若声明 `VRMC_node_constraint`，贴图回放会求解 rotation、roll 与 aim 约束。模型若声明 VRM 0.x 视线角度映射或 VRM 1.0 `lookAt` range map，视线会按该映射驱动表情权重或眼骨旋转。贴图若声明 glTF `samplers` 的 `wrapS` / `wrapT` / `magFilter` / `minFilter`，Repeat、ClampToEdge 和 MirroredRepeat 会改变 `[0,1]` 之外的 UV 如何落到贴图上，Nearest 与 Linear 会改变相邻纹素如何混合。带 mipmap 的 `minFilter` 使用对应的 nearest 或 linear，因为回放不生成 mipmap。未声明 sampler 的贴图仍使用原来的采样。材质若声明 VRM 0.x `VRM/UnlitTexture` 等 Unlit 着色器，或 glTF / VRM 1.0 `KHR_materials_unlit`，贴图回放会直接输出底色，跳过 lambert、MToon、GI、边缘光和发光。未声明 unlit 的材质仍使用原来的光照。VRM 0.x 残留的 `KHR_materials_unlit` 与 VRM 1.0 残留的 Unlit 着色器名会被忽略。网格若声明 glTF `COLOR_0`，顶点色会乘到材质底色上；VEC3 的 alpha 视为 1。未声明 COLOR_0 的网格仍使用原来的白色顶点色。COLOR_1 会被忽略。材质若声明 glTF `occlusionTexture`，会采样红色通道并按 `1 + strength * (occlusion.r - 1)` 乘到 GI 上；未声明 strength 时默认 1。未声明该贴图的材质仍使用原来的 GI。unlit 材质会跳过遮蔽。VRM 0.x 残留的 `_OcclusionMap` 与 VRM 1.0 残留的 MToon occlusion 键会被忽略。材质若声明 glTF `metallicRoughnessTexture`，或只声明 `metallicFactor` / `roughnessFactor`，会按 `metallicFactor * B` 与 `roughnessFactor * G` 加上高光；未声明 factor 时默认 1。缺失贴图时采样值视为 1。粗糙度为 1 时高光为 0。既未声明贴图也未声明 factor 的材质仍使用原来的光照。unlit 材质会跳过高光。VRM 0.x 残留的 `_MetallicGlossMap` 与 VRM 1.0 残留的 MToon metallic 键会被忽略。材质若声明 glTF `KHR_texture_transform`，会按 offset、rotation 与 scale 变换对应 UV。材质若声明 `textureInfo.texCoord` 为 1，该贴图会采样 TEXCOORD_1；为 2 时采样 TEXCOORD_2；为 3 时采样 TEXCOORD_3；为 4 时采样 TEXCOORD_4；为 5 时采样 TEXCOORD_5；为 6 时采样 TEXCOORD_6；为 7 时采样 TEXCOORD_7；为 8 时采样 TEXCOORD_8；为 9 时采样 TEXCOORD_9；为 10 时采样 TEXCOORD_10；为 11 时采样 TEXCOORD_11；为 12 时采样 TEXCOORD_12；为 13 时采样 TEXCOORD_13；为 14 时采样 TEXCOORD_14；为 15 时采样 TEXCOORD_15。`KHR_texture_transform.texCoord` 会覆盖该值。未声明 `texCoord` 的贴图仍使用 TEXCOORD_0。未声明 TEXCOORD_1、TEXCOORD_2、TEXCOORD_3、TEXCOORD_4、TEXCOORD_5、TEXCOORD_6、TEXCOORD_7、TEXCOORD_8、TEXCOORD_9、TEXCOORD_10、TEXCOORD_11、TEXCOORD_12、TEXCOORD_13、TEXCOORD_14 或 TEXCOORD_15 的网格复用 TEXCOORD_0。TEXCOORD_16 及后续集合仍不读取。VRM 0.x 残留的 `_MainTex_ST` 静止键与 VRM 1.0 残留的 MToon UV 键会被忽略。morph 若带 `NORMAL` 目标，贴图回放会在光照前应用这些法线增量。`isBinary` 表情会在超过 0.5 时视为 1，否则视为 0。VRM 1.0 的 `overrideBlink` / `overrideLookAt` / `overrideMouth` 会在表情生效时压低眨眼、视线和口型。
