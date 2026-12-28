# UPAP v1 计划状态

这是参考实现的持久计划记录。Cursor 画布「UPAP v1 规划」与本文件保持同步：https://cursor.com/canvas/store-e5e1fa74-2e8c-4896-8b98-56fec38a75ed/7e1b012e-9463-4b0d-9f48-7d989e87c9c1

状态对应参考实现 **0.59.0**。协议版本仍为 **UPAP v1**。

## 阶段状态

| 阶段 | 状态 | 仓库中已有 | 仍未闭环 |
| --- | --- | --- | --- |
| P0 规范冻结 | 已完成 | 英文规范、中文对照、带 payload 定义的 JSON Schema、错误码、核心词表、互斥组 | — |
| P1 线协议与运行时 | 已完成 | 本机 WebSocket JSON、hello/welcome、能力协商、动作/通道语义、可重叠说话标志、带 seq/clock 的 JSON 流、可选流确认、`puppet.changed`、`localMotion`、时间轴、分层仲裁、同层通道互斥组、假形象 | — |
| P2 符合性测试 | 已完成 | 共享套件覆盖协商、降级、打断、派生、口型、边听边说、附和打断、流序号与时钟、更换形象、localMotion、分层仲裁、viseme、会话规则与互斥组冲突 | — |
| P3 Live2D 适配器 | 已完成 | 参数/表情映射、口型、降级、`model3.json` / `cdi3.json` 检查、`CubismSink`、JSON sidecar、可选的用户自备 Cubism Core 运行时与贴图回放 | Cubism Core 本身仍留在仓库外，因为它单独授权且不可再分发 |
| P4 VRM 适配器 | 已完成 | 表情/头部/眨眼/口型/视线映射、VRM 0.x 与 VRM 1.0 的 `.vrm` / GLB 检查、viseme 互斥组、带皮肤的 glTF/VRM wgpu 回放、morph 位置与法线增量、humanoid 头颈姿态、表情材质颜色绑定、表情 UV 变换、表情发光色绑定、表情阴影色绑定、表情边缘光色绑定、表情 matcap 色绑定、表情描边色绑定、描边宽度、描边宽度乘贴图、阴影乘贴图、边缘光乘贴图、matcap 贴图、发光乘贴图、UV 动画、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、glTF occlusionTexture、glTF metallicRoughnessTexture、glTF metallicFactor / roughnessFactor、glTF KHR_texture_transform、glTF TEXCOORD_1 / textureInfo.texCoord、glTF TEXCOORD_2、glTF TEXCOORD_3、glTF TEXCOORD_4、二值表情、表情覆盖 | — |
| P5 最小桌宠宿主 | 已完成 | 同一套宿主逻辑切换 Live2D 与 VRM。浏览器检查器显示宿主渲染帧、动作语义、重叠说话，以及会发出 `puppet.changed` 的演示换肤。`--vrm` 绘制贴图资产。提供用户自备 Core 时，`--live2d` 绘制 Cubism drawable | — |
| P6 薄 SDK 与文档 | 已完成 | Rust 宿主 SDK、TypeScript/Web SDK、适配器 SDK、映射格式、快速开始、接入指南、`upap-debug`、带动作/通道目录的 `capability_tools` | — |

## 原计划仍未闭环的项

原计划中的 v1 项已在 0.7.0 关闭。Cubism Core 由用户提供路径后在运行时加载。本仓库仍不打包、不再分发 Cubism。

0.7.0 通过该 Core 加载 `.model3.json`，写入适配器参数和表情文件，并绘制得到的 drawable。未提供 Core 时，Live2D 仍走参数面、软件头模和 `--cubism-out` sidecar。

0.8.0 补上 VRM 执行缺口：检查器已经读取 VRM 1.0 的 `VRMC_vrm` 表情，但映射和贴图回放仍按 VRM 0.x 的 blendshape 名称和 mesh 下标处理。适配器现在会把 `A`/`aa`、`Blink_L`/`blinkLeft` 以及 VRM 0.x 预设名对应起来，渲染器会把 VRM 1.0 的 `morphTargetBinds.node` 解析到该节点上的 mesh。

0.9.0 补上 VRM 视线缺口：检查器和软件头模已经能按 `gaze.x` / `gaze.y` 移动眼睛，但贴图回放只写出 `LookX` / `LookY`，没有驱动 VRM look-at。适配器现在会把这两个通道展开到 `LookLeft`/`lookLeft` 及其他视线形状。渲染器做同样的展开；若模型没有视线 blendshape，则旋转 humanoid 眼部网格。

0.10.0 补上 VRM 姿态缺口：检查和映射已经声明 `head.yaw` / `head.pitch` / `head.roll`，但贴图回放忽略 glTF 皮肤，并且整模旋转。渲染器现在会应用关节权重和逆绑定矩阵，再按这些通道驱动 VRM 0.x / VRM 1.0 的 humanoid 头骨与颈骨。没有头部骨骼的资产仍使用原来的整模旋转。

0.11.0 补上 VRM 表情缺口：检查已经声明 `happy` 等表情，但贴图回放只应用 morph 绑定。渲染器现在会应用 VRM 0.x 的 `materialValues` `_Color` 绑定，以及 VRM 1.0 类型为 `color` 的 `materialColorBinds`。只改材质颜色的表情也会改变贴图画面。morph 表情、视线、皮肤和头颈姿态保持不变。

0.12.0 补上 VRM UV 表情缺口：检查已经声明这类表情，但贴图回放忽略 UV 绑定。渲染器现在会应用 VRM 0.x 的 `materialValues` `_MainTex_ST` 绑定，以及 VRM 1.0 的 `textureTransformBinds`。只改 UV 的表情也会改变贴图画面。morph 表情、材质颜色、视线、皮肤和头颈姿态保持不变。

0.13.0 补上 VRM 发光表情缺口：检查已经声明这类表情，但贴图回放忽略发光绑定。渲染器现在会应用 VRM 0.x 的 `materialValues` `_EmissionColor` 绑定，以及 VRM 1.0 类型为 `emissionColor` 的 `materialColorBinds`。只改发光色的表情也会点亮贴图画面。morph 表情、材质颜色、UV 变换、视线、皮肤和头颈姿态保持不变。

0.14.0 补上 VRM 阴影表情缺口：检查已经声明这类表情，但贴图回放忽略阴影绑定。渲染器现在会应用 VRM 0.x 的 `materialValues` `_ShadeColor` 绑定，以及 VRM 1.0 类型为 `shadeColor` 的 `materialColorBinds`。只改阴影色的表情也会改变贴图暗部。morph 表情、材质颜色、UV 变换、发光色、视线、皮肤和头颈姿态保持不变。

0.15.0 补上 VRM 边缘光表情缺口：检查已经声明这类表情，但贴图回放忽略边缘光绑定。渲染器现在会应用 VRM 0.x 的 `materialValues` `_RimColor` 绑定，以及 VRM 1.0 类型为 `rimColor` 的 `materialColorBinds`。只改边缘光色的表情也会点亮贴图轮廓。默认边缘光为黑色，现有光照保持不变。morph 表情、材质颜色、UV 变换、发光色、阴影色、视线、皮肤和头颈姿态保持不变。

0.16.0 补上 VRM matcap 表情缺口：检查已经声明这类表情，但贴图回放忽略 matcap 绑定。渲染器现在会应用 VRM 0.x 的 `materialValues` `_MatCapColor` 绑定，以及 VRM 1.0 类型为 `matcapColor` 的 `materialColorBinds`，再按视线空间法线做球面采样。只改 matcap 色的表情也会点亮贴图画面。默认 matcap 为黑色，现有光照保持不变。morph 表情、材质颜色、UV 变换、发光色、阴影色、边缘光色、视线、皮肤和头颈姿态保持不变。

0.17.0 补上 VRM 描边表情缺口：检查已经声明这类表情，但贴图回放忽略描边绑定。渲染器现在会应用 VRM 0.x 的 `materialValues` `_OutlineColor` 绑定，以及 VRM 1.0 类型为 `outlineColor` 的 `materialColorBinds`，再沿轮廓画出扩张外壳。只改描边色的表情也会改变贴图画面。默认描边为黑色，现有光照保持不变。morph 表情、材质颜色、UV 变换、发光色、阴影色、边缘光色、matcap 色、视线、皮肤和头颈姿态保持不变。

0.18.0 补上 VRM morph 法线缺口：检查和映射已经声明 `A` / `aa`、`happy` 等 morph，贴图回放也已经应用位置增量，但忽略 morph 的 `NORMAL` 目标。渲染器现在会在皮肤和光照之前加上这些法线增量。只改法线的 morph 也会改变贴图画面。位置 morph、材质颜色、UV 变换、发光色、阴影色、边缘光色、matcap 色、描边色、视线、皮肤和头颈姿态保持不变。

0.19.0 补上 VRM 表情控制缺口：检查已经声明 `happy` 等表情，但贴图回放按线性权重应用全部表情，眨眼、视线和口型也会同时生效。渲染器现在会把 VRM 0.x / VRM 1.0 的 `isBinary` 表情在 0.5 处取整，并应用 VRM 1.0 的 `overrideBlink`、`overrideLookAt` 和 `overrideMouth`，让阻挡或混合覆盖压低这些程序化权重。morph、材质颜色、UV 变换、发光色、阴影色、边缘光色、matcap 色、描边色、视线、皮肤和头颈姿态保持不变。

0.20.0 补上 VRM 描边宽度缺口：0.17.0 已经能按表情描边色画出轮廓外壳，但所有外壳都使用固定宽度。渲染器现在会读取 VRM 0.x 的 `_OutlineWidth` / `_OutlineWidthMode` 以及 VRM 1.0 的 `outlineWidthFactor` / `outlineWidthMode`，并应用 VRM 0.x 的 `_OutlineWidth` 材质绑定。更宽的描边会改变贴图画面。未声明宽度的材质仍使用原来的默认外壳。morph、材质颜色、UV 变换、发光色、阴影色、边缘光色、matcap 色、描边色、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.21.0 补上 VRM 描边宽度乘贴图缺口：0.20.0 已经能按声明宽度扩张轮廓外壳，但每个顶点都使用同一宽度。渲染器现在会读取 VRM 0.x 的 `_OutlineWidthTexture` 以及 VRM 1.0 的 `outlineWidthMultiplyTexture`，再按贴图绿色通道乘到每个顶点的描边宽度上。被遮罩的描边会改变贴图画面。未声明该贴图的材质仍使用原来的未遮罩外壳。morph、材质颜色、UV 变换、发光色、阴影色、边缘光色、matcap 色、描边色、描边宽度、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.22.0 补上 VRM 阴影乘贴图缺口：0.14.0 已经能把暗部混向声明的阴影色，但每个像素都使用同一颜色。渲染器现在会读取 VRM 0.x 的 `_ShadeTexture` 以及 VRM 1.0 的 `shadeMultiplyTexture`，再把阴影色乘上该贴图。带阴影乘贴图的材质会改变贴图画面。未声明该贴图的材质仍使用原来的未贴图阴影。morph、材质颜色、UV 变换、发光色、阴影色、边缘光色、matcap 色、描边色、描边宽度、描边宽度乘贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.23.0 补上 VRM 边缘光乘贴图缺口：0.15.0 已经能用声明的边缘光色点亮轮廓，但每个像素都使用同一颜色。渲染器现在会读取 VRM 0.x 的 `_RimTexture` 以及 VRM 1.0 的 `rimMultiplyTexture`，再把边缘光色乘上该贴图。带边缘光乘贴图的材质会改变贴图画面。未声明该贴图的材质仍使用原来的未贴图边缘光。morph、材质颜色、UV 变换、发光色、阴影色、阴影乘贴图、边缘光色、matcap 色、描边色、描边宽度、描边宽度乘贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.24.0 补上 VRM matcap 贴图缺口：0.16.0 已经能用声明的 matcap 色和程序化球面采样点亮贴图画面，但每个像素都忽略已指定的 matcap 贴图。渲染器现在会读取 VRM 0.x 的 `_SphereAdd` 以及 VRM 1.0 的 `matcapTexture`，再按视线空间法线采样该贴图。带 matcap 贴图的材质会改变贴图画面。未声明该贴图的材质仍使用原来的程序化球面 matcap。morph、材质颜色、UV 变换、发光色、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、matcap 色、描边色、描边宽度、描边宽度乘贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.25.0 补上 VRM 发光乘贴图缺口：0.13.0 已经能用声明的发光色点亮贴图画面，但每个像素都使用同一颜色。渲染器现在会读取 VRM 0.x 的 `_EmissionMap` 以及 glTF / VRM 1.0 的 `emissiveTexture`，再把发光色乘上该贴图。带发光乘贴图的材质会改变贴图画面。未声明该贴图的材质仍使用原来的未贴图发光。morph、材质颜色、UV 变换、发光色、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.26.0 补上 VRM UV 动画缺口：贴图回放已经会采样底色、阴影、边缘光、发光和描边宽度贴图，但每次采样都使用静止 UV。渲染器现在会读取 VRM 0.x 的 `_UvAnimScrollX` / `_UvAnimScrollY` / `_UvAnimRotation` / `_UvAnimMaskTexture`，以及 VRM 1.0 的 `uvAnimationScrollXSpeedFactor` / `uvAnimationScrollYSpeedFactor` / `uvAnimationRotationSpeedFactor` / `uvAnimationMaskTexture`，再按时间滚动或旋转这些 UV。未声明该动画的材质仍使用原来的静止 UV。matcap 仍按视线空间法线采样。morph、材质颜色、UV 变换、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.27.0 补上 VRM MToon 着色偏移与卡通过渡缺口：0.14.0 已经能把暗部混向声明的阴影色，但每个像素都使用固定的 lambert 过渡。渲染器现在会读取 VRM 0.x 的 `_ShadeShift` / `_ShadeToony`，以及 VRM 1.0 的 `shadingShiftFactor` / `shadingToonyFactor`，按 UniVRM 迁移公式转换 VRM 0.x 取值，再应用 MToon 的 linearstep 过渡。未声明这两项的材质仍使用原来的 lambert 光照。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.28.0 补上 VRM 着色混合贴图缺口：0.27.0 已经能按 MToon 偏移与卡通过渡计算明暗，但每个像素都使用同一光照。渲染器现在会读取 VRM 0.x 的 `_ShadingGradeTexture` / `_ShadingGradeRate`，按 UniVRM 的 shading grade 公式压暗光照后再进入 0.x 的明暗过渡。同时读取 VRM 1.0 的 `shadingShiftTexture` / `shadingShiftTexture.scale`，按线性空间采样该贴图，再把红色通道乘上缩放后加到着色偏移上。未声明这些贴图的材质仍使用原来的光照。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.29.0 补上 VRM 边缘光 fresnel 与 lift 缺口：0.15.0 已经能用声明的边缘光色点亮轮廓，但每个像素都使用固定的 fresnel 指数 2。渲染器现在会读取 VRM 0.x 的 `_RimFresnelPower` / `_RimLift`，以及 VRM 1.0 的 `parametricRimFresnelPowerFactor` / `parametricRimLiftFactor`，再按 `pow(saturate(1 - dot(N, V) + lift), fresnel)` 计算轮廓光形状。未声明这两项的材质仍使用原来的指数 2 边缘光。VRM 0.x 表情也可以绑定 `_RimFresnelPower` / `_RimLift`。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.30.0 补上 VRM 边缘光光照混合缺口：0.15.0 已经能把声明的边缘光色按自发光方式叠加上去，周围光照不会改变边缘光。渲染器现在会读取 VRM 0.x 的 `_RimLightingMix`，以及 VRM 1.0 的 `rimLightingMixFactor`，再把 parametric rim 乘上边缘光贴图，并按 `lerp(1, lighting, mix)` 混入当前光照因子，而不是阴影色。VRM 1.0 会先把 matcap 与 parametric rim 相加再做这次相乘。VRM 0.x 的 matcap 仍独立叠加，不乘 `_RimTexture` 或 `_RimLightingMix`。未声明 `_RimLightingMix` 的 VRM 0.x 材质仍使用原来的未混合边缘光。未声明 `rimLightingMixFactor` 的 VRM 1.0 材质使用规范默认值 1.0。VRM 0.x 表情也可以绑定 `_RimLightingMix`。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.31.0 补上 VRM 描边光照混合缺口：0.17.0 已经能按声明的描边色画出未受光照的轮廓外壳，周围光照不会改变描边。渲染器现在会读取 VRM 0.x 的 `_OutlineLightingMix`，以及 VRM 1.0 的 `outlineLightingMixFactor`，再把描边色按 `lerp(1, surfaceShading, mix)` 乘上表面着色结果。VRM 0.x 使用已着色的表面色，描边不混入 rim、matcap 或 emission。VRM 1.0 使用 `baseCol = lighting + emission + rim`，其中 lighting 是已着色的表面色。未声明 `_OutlineLightingMix` 的 VRM 0.x 材质仍使用原来的未混合描边。未声明 `outlineLightingMixFactor` 的 VRM 1.0 MToon 材质使用规范默认值 1.0。VRM 0.x 表情也可以绑定 `_OutlineLightingMix`。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.32.0 补上多皮肤桌宠所需的操控语义：动作和通道声明标题、说明、别名和意图；`derive` 说明 controller 能否提交时间轴；说话标志可以重叠，因此可以边听边说；`channel.stream` 可带 `seq` 与 `clockMs`，并在 `streamAck` 为 `none` 时省略逐帧 `ok`；更换已加载形象会发出 `puppet.changed`，controller 必须重新读取能力；`localMotion` 声明形象自己完成的 idle 行为。线路 hello 版本仍为 `1.0`。crate 版本继续保持 `0.x.y`。渲染、皮肤包格式、音频、TTS 和官方 MCP 绑定不在本次变更内。

0.33.0 补上 VRM GI 均衡缺口：贴图回放已经能给表面做直接光照，但没有全局光照项。渲染器现在用半球 `rawGi`，按 `gi(n) = lerp(rawGi(n), uniformedGi, giEqualization)` 计算后再加上 `gi * litColor`。VRM 0.x 读取 `_IndirectLightIntensity`，并用 `giEqualization = 1 - intensity` 转换。VRM 1.0 读取 `giEqualizationFactor`。未声明 `_IndirectLightIntensity` 的 VRM 0.x 材质仍使用原来的光照，不加 GI 项。未声明 `giEqualizationFactor` 的 VRM 1.0 MToon 材质使用规范默认值 0.9。VRM 0.x 表情也可以绑定 `_IndirectLightIntensity`。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.34.0 补上 VRM 法线贴图缺口：贴图回放已经能用顶点法线和 morph 法线做光照，但忽略切线空间凹凸贴图。渲染器现在会读取 VRM 0.x 的 `_BumpMap` / `_BumpScale`，以及 glTF / VRM 1.0 的 `normalTexture` / `normalTexture.scale`；网格没有 `TANGENT` 时会按位置和 UV 计算切线，再在光照、GI、边缘光和 matcap 之前扰动着色法线。未声明该贴图的材质仍使用原来的几何法线。缩放为 0 时，贴图法线仍朝向几何表面。VRM 0.x 表情也可以绑定 `_BumpScale`。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.35.0 补上 VRM 接收阴影缺口：贴图回放已经能给表面做直接光照，但不会接收投射阴影。渲染器现在会按当前网格生成方向光阴影图。VRM 0.x 读取 `_ReceiveShadowRate`，并按 UniVRM 公式 `shadowAttenuation * lerp(1, shadowAttenuation, rate)` 在 shading grade 和 toon 斜坡之前乘到 `[0,1]` 光照强度上。未声明 `_ReceiveShadowRate` 的 VRM 0.x 材质仍使用原来的光照，不接收阴影。VRM 0.x 表情也可以绑定 `_ReceiveShadowRate`。`VRMC_materials_mtoon` 1.0 没有接收阴影材质字段，因此 VRM 1.0 MToon 回放把接收投射阴影作为渲染器行为，并忽略残留的 `receiveShadowRate` 键。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.36.0 补上 VRM 接收阴影乘贴图缺口：0.35.0 已经能按 `_ReceiveShadowRate` 接收投射阴影，但每个像素都使用同一比率。渲染器现在会读取 VRM 0.x 的 `_ReceiveShadowTexture`，再把接收阴影率乘上该贴图的红色通道，然后应用 UniVRM 公式 `shadowAttenuation * lerp(1, shadowAttenuation, rate * texture.r)`。未声明该贴图的材质仍使用原来的未贴图接收阴影。`VRMC_materials_mtoon` 1.0 没有接收阴影贴图字段，因此 VRM 1.0 MToon 回放忽略残留的接收阴影贴图键。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.37.0 补上 VRM 光色衰减缺口：贴图回放已经能给表面做直接光照并加上 GI，但忽略 `_LightColorAttenuation`。渲染器现在会读取 VRM 0.x 的 `_LightColorAttenuation`，并按 UniVRM 公式 `lerp(color, max(EPSILON_FP16, max(r, g, b)), attenuation)` 作用到方向光颜色和 GI。方向光保持白色，因此声明该值后主要会把 GI 去饱和到最亮通道。未声明 `_LightColorAttenuation` 的材质仍使用原来的光照。VRM 0.x 表情也可以绑定 `_LightColorAttenuation`。`VRMC_materials_mtoon` 1.0 没有光色衰减字段，因此 VRM 1.0 MToon 回放忽略残留的 `lightColorAttenuation` 键。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.38.0 补上 VRM 描边最大距离缺口：贴图回放已经能画屏幕坐标描边，但每条屏幕描边都保持同一宽度。渲染器现在会读取 VRM 0.x 的 `_OutlineScaledMaxDistance`，并按 UniVRM 公式用 `min(depth, maxDistance) / depth` 缩小屏幕描边。未声明 `_OutlineScaledMaxDistance` 的材质仍使用原来的屏幕描边宽度。世界坐标描边忽略该值。VRM 0.x 表情也可以绑定 `_OutlineScaledMaxDistance`。`VRMC_materials_mtoon` 1.0 没有描边最大距离字段，因此 VRM 1.0 MToon 回放忽略残留的 `outlineScaledMaxDistance` 键。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.39.0 补上 VRM 描边颜色模式缺口：0.31.0 已经能把声明的 `_OutlineLightingMix` 混进描边，但忽略 `_OutlineColorMode`。渲染器现在会读取 VRM 0.x 的 `_OutlineColorMode`。FixedColor 即使声明了光照混合，描边仍保持未混合。MixedLighting 会应用已声明的混合；未声明混合时使用 UniVRM 默认值 1.0。未声明 `_OutlineColorMode` 的材质仍使用原来的描边光照。VRM 0.x 表情也可以绑定 `_OutlineColorMode`。`VRMC_materials_mtoon` 1.0 没有描边颜色模式字段，因此 VRM 1.0 MToon 回放忽略残留的 `outlineColorMode` 键。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.41.0 补上 VRM 裁剪阈值缺口：贴图回放已经会采样底色 alpha，但忽略 `_Cutoff`。渲染器现在会在 VRM 0.x `_BlendMode` 为 Cutout 时应用裁剪阈值。底色 alpha 低于 `_Cutoff` 的片段会被丢弃。未使用 Cutout 的材质仍使用原来的绘制，即使材质里存了 `_Cutoff`。VRM 0.x 表情也可以绑定 `_Cutoff`。VRM 1.0 使用 glTF 的 `alphaMode` `MASK` 与 `alphaCutoff`，未声明时默认 0.5。残留的 MToon `cutoff` 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.42.0 补上 VRM 混合模式缺口：贴图回放已经会采样底色 alpha，但忽略 Transparent 的 `_BlendMode`。渲染器现在会在 VRM 0.x `_BlendMode` 为 Transparent 或 TransparentWithZWrite 时应用混合。透明片段按底色 alpha 与帧缓冲混合。Transparent 不写深度。TransparentWithZWrite 仍写深度。不透明网格先画，透明网格后画。未使用 Transparent 的材质仍使用原来的绘制。VRM 0.x 表情也可以绑定 `_BlendMode`。VRM 1.0 使用 glTF 的 `alphaMode` `BLEND`，`transparentWithZWrite` 对应 TransparentWithZWrite。残留的 MToon `blendMode` 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.43.0 补上 VRM 渲染队列缺口：0.42.0 已经先画不透明网格再画透明网格，但同一通道内仍按原来的网格顺序绘制。渲染器现在会读取 VRM 0.x 的 `renderQueue` 以及 VRM 1.0 的 `renderQueueOffsetNumber`，再在同一通道内按队列从低到高绘制。VRM 0.x 的 `-1` 视为未声明。VRM 1.0 的 `renderQueueOffsetNumber` 只在 `alphaMode` 为 `BLEND` 时生效：TransparentWithZWrite 限制在 `0..=9`，Transparent 限制在 `-9..=0`。OPAQUE 与 MASK 的偏移保持 0。默认队列为 Opaque 2000、MASK/Cutout 2450、TransparentWithZWrite 2501、Transparent 3000。VRM 1.0 的 `MASK` 对应 Cutout。未声明该项的材质仍保持原来的绘制顺序。残留的 MToon `renderQueue` 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.44.0 补上 VRM 第一人称网格标注缺口：贴图回放已经能从桌宠相机画出全部网格，但忽略 VRM 的 firstPerson 网格标注。渲染器现在会读取 VRM 0.x 的 `firstPerson.meshAnnotations` / `firstPersonBone`，以及 VRM 1.0 的 `firstPerson.meshAnnotations`。默认第三人称视图会隐藏 `FirstPersonOnly` / `firstPersonOnly` 网格。`--first-person` 会隐藏 `ThirdPersonOnly` / `thirdPersonOnly` 网格。`Auto` / `auto` 会隐藏权重落在第一人称骨骼及其子孙上的三角形。未标注的网格按 `Auto` 处理。未声明 firstPerson 的模型仍使用原来的第三人称绘制。VRM 1.0 残留的 `firstPersonFlag` 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.45.0 补上 VRM 弹簧骨缺口：贴图回放已经能按皮肤变形网格，并驱动 humanoid 头骨和颈骨，但头发和衣服仍停在静止姿态。渲染器现在会读取 VRM 0.x 的 `secondaryAnimation.boneGroups` / `colliderGroups`，以及 VRM 1.0 的 `VRMC_springBone` 弹簧、碰撞体和碰撞组。每个弹簧关节保留 Verlet 尾点，应用刚度、阻力和重力，再把骨骼转向该尾点。球体和胶囊碰撞体会按 `hitRadius` 把尾点推出。VRM 0.x 列出链条根节点，渲染器再遍历全部子孙。每个 VRM 0.x 关节用第一个子节点作为 Tail；没有子节点时追加 7cm 叶尾。VRM 1.0 列出每一个关节，但末关节只作为前一关节的 Tail，不单独模拟，也不单独旋转。声明 `center` 时，惯性在该节点的局部空间保存和计算，重力仍用世界空间。未声明弹簧骨的模型仍保持原来的静止姿态。VRM 1.0 残留的 `secondaryAnimation` 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.59.0 补上 glTF TEXCOORD_4 缺口：0.58.0 已经能在 `texCoord` 为 3 时采样 TEXCOORD_3，但 `texCoord` 为 4 时仍回退到 TEXCOORD_0。渲染器现在会读取网格 TEXCOORD_4。`texCoord` 为 4 时采样 TEXCOORD_4。`KHR_texture_transform.texCoord` 会覆盖 `textureInfo.texCoord`。底色只使用 `baseColorTexture` 的集合。只在 `metallicRoughnessTexture` 或其他次级贴图上声明的 `texCoord` 不会移动底色。未声明 `texCoord` 的材质仍使用 TEXCOORD_0。未声明 TEXCOORD_4 的网格复用 TEXCOORD_0。TEXCOORD_5 及后续集合仍不读取。VRM 0.x 残留的 `_MainTex_ST` 静止键，以及 VRM 1.0 残留的 MToon UV 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、glTF occlusionTexture、glTF metallicRoughnessTexture、glTF metallicFactor / roughnessFactor、glTF KHR_texture_transform、glTF TEXCOORD_1 / textureInfo.texCoord、glTF TEXCOORD_2、glTF TEXCOORD_3、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.58.0 补上 glTF TEXCOORD_3 缺口：0.57.0 已经能在 `texCoord` 为 2 时采样 TEXCOORD_2，但 `texCoord` 为 3 时仍回退到 TEXCOORD_0。渲染器现在会读取网格 TEXCOORD_3。`texCoord` 为 3 时采样 TEXCOORD_3。`KHR_texture_transform.texCoord` 会覆盖 `textureInfo.texCoord`。底色只使用 `baseColorTexture` 的集合。只在 `metallicRoughnessTexture` 或其他次级贴图上声明的 `texCoord` 不会移动底色。未声明 `texCoord` 的材质仍使用 TEXCOORD_0。未声明 TEXCOORD_3 的网格复用 TEXCOORD_0。TEXCOORD_4 及后续集合仍不读取。VRM 0.x 残留的 `_MainTex_ST` 静止键，以及 VRM 1.0 残留的 MToon UV 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、glTF occlusionTexture、glTF metallicRoughnessTexture、glTF metallicFactor / roughnessFactor、glTF KHR_texture_transform、glTF TEXCOORD_1 / textureInfo.texCoord、glTF TEXCOORD_2、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.57.0 补上 glTF TEXCOORD_2 缺口：0.56.0 已经能在 `texCoord` 为 1 时采样 TEXCOORD_1，但 `texCoord` 为 2 时仍回退到 TEXCOORD_0。渲染器现在会读取网格 TEXCOORD_2。`texCoord` 为 2 时采样 TEXCOORD_2。`KHR_texture_transform.texCoord` 会覆盖 `textureInfo.texCoord`。底色只使用 `baseColorTexture` 的集合。只在 `metallicRoughnessTexture` 或其他次级贴图上声明的 `texCoord` 不会移动底色。未声明 `texCoord` 的材质仍使用 TEXCOORD_0。未声明 TEXCOORD_2 的网格复用 TEXCOORD_0。TEXCOORD_3 及后续集合仍不读取。VRM 0.x 残留的 `_MainTex_ST` 静止键，以及 VRM 1.0 残留的 MToon UV 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、glTF occlusionTexture、glTF metallicRoughnessTexture、glTF metallicFactor / roughnessFactor、glTF KHR_texture_transform、glTF TEXCOORD_1 / textureInfo.texCoord、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.56.0 补上 glTF TEXCOORD_1 / textureInfo.texCoord 缺口：0.55.0 已经能按 KHR_texture_transform 变换 UV，但每张贴图仍采样 TEXCOORD_0。渲染器现在会读取网格 TEXCOORD_1 和每张贴图 textureInfo 的 `texCoord`。`texCoord` 为 1 时采样 TEXCOORD_1。`KHR_texture_transform.texCoord` 会覆盖 `textureInfo.texCoord`。底色只使用 `baseColorTexture` 的集合。只在 `metallicRoughnessTexture` 或其他次级贴图上声明的 `texCoord` 不会移动底色。未声明 `texCoord` 的材质仍使用 TEXCOORD_0。未声明 TEXCOORD_1 的网格复用 TEXCOORD_0。TEXCOORD_2 及后续集合仍不读取。VRM 0.x 残留的 `_MainTex_ST` 静止键，以及 VRM 1.0 残留的 MToon UV 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、glTF occlusionTexture、glTF metallicRoughnessTexture、glTF metallicFactor / roughnessFactor、glTF KHR_texture_transform、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.55.0 补上 glTF KHR_texture_transform 缺口：贴图回放已经会采样 TEXCOORD_0，表情 UV 绑定也可以移动这些采样，但材质在 `baseColorTexture` 或其他贴图上声明的 `KHR_texture_transform` 仍使用原来的 UV。渲染器现在会读取每张贴图 textureInfo 上的 `offset`、`rotation` 与 `scale`，再按先缩放、再绕原点逆时针旋转、最后平移的顺序，在表情 UV 变换和 UV 动画之后、采样该贴图时应用。底色只使用 `baseColorTexture` 的变换。只在 `metallicRoughnessTexture` 或其他次级贴图上声明的变换不会移动底色。恒等取值保持原来的采样。未声明该扩展的材质仍使用原来的 UV。TEXCOORD_1 仍不读取。VRM 0.x 残留的 `_MainTex_ST` 静止键，以及 VRM 1.0 残留的 MToon UV 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、glTF occlusionTexture、glTF metallicRoughnessTexture、glTF metallicFactor / roughnessFactor、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.54.0 补上 glTF metallicFactor / roughnessFactor 缺口：0.53.0 已经能按 `metallicRoughnessTexture` 加上高光，但只声明 `metallicFactor` 或 `roughnessFactor`、没有该贴图的材质仍使用原来的光照。渲染器现在会把缺失贴图视为采样值 `1`，再按 `metallic = metallicFactor * B` 与 `roughness = roughnessFactor * G` 计算。未声明 factor 时默认 1。粗糙度为 1 时高光为 0。既未声明贴图也未声明 factor 的材质仍使用原来的光照。unlit 材质会随其余光照一起跳过高光。VRM 0.x 残留的 `_MetallicGlossMap` 键，以及 VRM 1.0 残留的 MToon metallic 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、glTF occlusionTexture、glTF metallicRoughnessTexture、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.53.0 补上 glTF metallicRoughnessTexture 缺口：贴图回放已经会采样底色，也可以对 unlit 材质跳过光照，但忽略 glTF `metallicRoughnessTexture`。渲染器现在会读取 `metallicRoughnessTexture`、`metallicFactor` 与 `roughnessFactor`，采样绿色粗糙度通道和蓝色金属度通道，并按 `metallicFactor * B` 与 `roughnessFactor * G` 加上 Blinn-Phong 高光。未声明 factor 时默认 1。粗糙度为 1 时高光为 0。未声明该贴图的材质仍使用原来的光照。unlit 材质会随其余光照一起跳过高光。VRM 0.x 残留的 `_MetallicGlossMap` 键，以及 VRM 1.0 残留的 MToon metallic 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、glTF occlusionTexture、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.52.0 补上 glTF occlusionTexture 缺口：贴图回放已经能做 GI 均衡，但忽略 glTF `occlusionTexture`。渲染器现在会读取 `occlusionTexture` 与 `occlusionTexture.strength`，采样红色通道，并按 `1 + strength * (occlusion.r - 1)` 乘到 GI 上。未声明 strength 时默认 1。未声明该贴图的材质仍使用原来的 GI。unlit 材质会随其余光照一起跳过遮蔽。VRM 0.x 残留的 `_OcclusionMap` 键，以及 VRM 1.0 残留的 MToon occlusion 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、glTF COLOR_0 顶点色、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.51.0 补上 glTF COLOR_0 顶点色缺口：贴图回放已经会采样底色，也可以对 unlit 材质跳过光照，但忽略网格上的 COLOR_0。渲染器现在会读取 glTF `COLOR_0`，并把它乘到材质底色上。VEC3 颜色的 alpha 视为 1。未声明 COLOR_0 的网格仍使用原来的白色顶点色。COLOR_1 及后续集合会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、unlit 材质、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.50.0 补上 unlit 材质缺口：贴图回放已经会按声明的包裹与过滤采样底色，但所有材质仍走 lambert 或 MToon 光照。渲染器现在会读取 VRM 0.x 的 Unlit 着色器名，以及 glTF / VRM 1.0 的 `KHR_materials_unlit`。Unlit 材质直接输出底色，并跳过 lambert、MToon、GI、边缘光和发光。裁剪阈值、混合和裁剪模式仍生效。未声明 unlit 的材质仍使用原来的光照。VRM 0.x 残留的 `KHR_materials_unlit` 键，以及 VRM 1.0 残留的 Unlit 着色器名会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、glTF sampler 包裹与过滤、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.49.0 补上 glTF sampler 包裹与过滤缺口：贴图回放已经会采样底色和其他材质贴图，但每次采样都使用重复包裹和固定过滤。渲染器现在会读取 glTF `samplers` 的 `wrapS` / `wrapT` / `magFilter` / `minFilter`。Repeat、ClampToEdge 和 MirroredRepeat 会改变 `[0,1]` 之外的 UV 如何落到贴图上。Nearest 与 Linear 会改变相邻纹素如何混合。带 mipmap 的 minFilter 使用对应的 nearest 或 linear，因为回放不生成 mipmap。未声明 sampler 的贴图仍使用原来的采样。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、第一人称相机偏移、弹簧骨、节点约束、视线范围映射、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.48.0 补上 VRM 第一人称相机偏移缺口：0.44.0 已经能按 firstPerson 网格标注隐藏网格，但 `--first-person` 仍使用桌宠原来的第三人称相机。渲染器现在会读取 VRM 0.x 的 `firstPerson.firstPersonBoneOffset`，以及 VRM 1.0 的 `lookAt.offsetFromHeadBone`。存在第一人称骨骼或头骨时，第一人称回放会把相机放到该骨骼的当前姿态位置加上偏移。VRM 0.x 会把 `firstPersonBoneOffset` 从 Unity 坐标转成 `(x, y, -z)`，并沿骨骼局部 -Z 看出去。VRM 1.0 保持 `offsetFromHeadBone` 的 glTF 坐标，并沿局部 +Z 看出去。第一人称回放使用 70 度视野，并略向下看，这样 Auto 隐藏头部后仍能看到剩余身体。未声明偏移时默认 `[0, 0.06, 0]`。没有第一人称骨骼的模型仍使用原来的第三人称相机。第三人称回放保持不变。VRM 0.x 残留的 VRM 1.0 `offsetFromHeadBone` 键，以及 VRM 1.0 残留的 `firstPersonBoneOffset` 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、弹簧骨、节点约束、视线范围映射、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.47.0 补上 VRM 视线范围映射缺口：0.9.0 已经能把 `LookX` / `LookY` 展开到视线表情，或旋转 humanoid 眼骨网格，但所有模型都使用线性权重和固定 10 度转眼。渲染器现在会读取 VRM 0.x 的 `firstPerson.lookAtTypeName` 与角度映射，以及 VRM 1.0 的 `lookAt.type` 和 `rangeMapHorizontalInner` / `rangeMapHorizontalOuter` / `rangeMapVerticalDown` / `rangeMapVerticalUp`。表情视线按 `min(abs(angle), inputMaxValue) / inputMaxValue * outputScale` 映射偏航与俯仰，左右都使用外侧映射。骨骼视线对内侧眼睛使用内侧映射，对外侧眼睛使用外侧映射。`inputMaxValue` 为 0 时，静止输出 0，否则输出 `outputScale`。未声明 look-at 的模型仍使用原来的推断类型和默认映射。VRM 0.x 残留的 VRM 1.0 `lookAt` 键，以及 VRM 1.0 残留的 `lookAtTypeName` 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、弹簧骨、节点约束、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.46.0 补上 VRM 节点约束缺口：贴图回放已经能驱动 humanoid 头颈姿态并模拟弹簧骨，但忽略 VRM 1.0 的 `VRMC_node_constraint`。渲染器现在会读取节点上的 rotation、roll 与 aim 约束。rotation 约束复制源节点相对静止姿态的局部旋转。roll 约束只传递声明轴上的扭转。aim 约束旋转目标节点，使声明轴指向源节点的世界坐标。权重从目标静止旋转球面插值，未声明时默认 1.0。约束在头颈姿态之后、弹簧骨之前求解，并先更新源节点上的约束。未声明节点约束的模型仍保持原来的姿态。VRM 0.x 残留的 `VRMC_node_constraint` 键会被忽略。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、裁剪模式、裁剪阈值、混合模式、渲染队列偏移、第一人称网格标注、弹簧骨、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

0.40.0 补上 VRM 裁剪模式缺口：贴图回放已经能画出每个三角形的两面，但忽略 `_CullMode`。渲染器现在会读取 VRM 0.x 的 `_CullMode`。Off 绘制双面。Front 剔除正面。Back 剔除背面。描边外壳保持原绕序，因此 Off/Back 仍保留朝向相机的描边。若声明 UniVRM 的 `_OutlineCullMode`，会按该外壳重映射。未声明 `_CullMode` 的材质仍使用原来的双面绘制。VRM 0.x 表情也可以绑定 `_CullMode`。`VRMC_materials_mtoon` 1.0 没有裁剪模式字段，因此残留的 `cullMode` 键会被忽略。VRM 1.0 的 `doubleSided` 对应 Cull Off。morph、材质颜色、UV 变换、UV 动画、发光色、发光乘贴图、阴影色、阴影乘贴图、边缘光色、边缘光乘贴图、边缘光 fresnel 与 lift、边缘光光照混合、描边光照混合、GI 均衡、法线贴图、接收阴影率、接收阴影乘贴图、光色衰减、描边最大距离、描边颜色模式、matcap 色、matcap 贴图、描边色、描边宽度、描边宽度乘贴图、MToon 着色偏移与卡通过渡、着色 grade 贴图、着色偏移贴图、二值表情、表情覆盖、视线、皮肤和头颈姿态保持不变。

## v1 范围外

- 音频传输与 TTS
- Inochi2D 参考适配器
- 局域网发现与跨设备会话
- 多形象同屏
- 全身与手指表演
- 官方 MCP 绑定

`capability_tools` 是给宿主或大模型用的薄工具描述，不是官方 MCP 绑定。

## 语言与许可

- 协议与第一份可执行描述：Rust
- Web 检查器与 TypeScript SDK：TypeScript/JavaScript
- Live2D Cubism Core 留在本仓库之外，因为它单独授权且不可再分发
- 仓库许可证：[Apache-2.0](../LICENSE)
