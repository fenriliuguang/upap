# UPAP v1 计划状态

这是参考实现的持久计划记录。0.6.0 的 Cursor 画布「UPAP v1 规划」与本文件保持同步：https://cursor.com/canvas/store-e5e1fa74-2e8c-4896-8b98-56fec38a75ed/0aeed2a7-d74e-4cc2-b16b-21d2d9330f75

状态对应参考实现 **0.6.0**。协议版本仍为 **UPAP v1**。

## 阶段状态

| 阶段 | 状态 | 仓库中已有 | 仍未闭环 |
| --- | --- | --- | --- |
| P0 规范冻结 | 已完成 | 英文规范、中文对照、带 payload 定义的 JSON Schema、错误码、核心词表、互斥组 | — |
| P1 线协议与运行时 | 已完成 | 本机 WebSocket JSON、hello/welcome、能力协商、时间轴、分层仲裁、同层通道互斥组、假形象 | — |
| P2 符合性测试 | 已完成 | 共享套件覆盖协商、降级、打断、派生、口型、分层仲裁、viseme、会话规则与互斥组冲突 | — |
| P3 Live2D 适配器 | 部分完成 | 参数/表情映射、口型、降级、`model3.json` / `cdi3.json` 检查、`native_snapshot()`、Cubism sink 与 JSON sidecar | Cubism SDK 运行时仍在仓库外。Cubism SDK 不开源，本仓库不打包 |
| P4 VRM 适配器 | 已完成 | 表情/头部/眨眼/口型映射、`.vrm` / GLB 检查、viseme 互斥组、带贴图的 glTF/VRM wgpu 回放 | — |
| P5 最小桌宠宿主 | 已完成 | 同一套宿主逻辑切换 Live2D 与 VRM，完成说话、点头、派生侧头眨眼和打断。浏览器检查器与原生窗口都可用。`--vrm` 会绘制已加载的贴图资产 | — |
| P6 薄 SDK 与文档 | 已完成 | Rust 宿主 SDK、TypeScript/Web SDK、适配器 SDK、映射格式、快速开始、接入指南、`upap-debug`、`capability_tools` | — |

## 原计划仍未闭环的项

这些项出现在原始计划中，0.6.0 尚未关闭：

- 在本仓库内接入官方 Live2D Cubism SDK 运行时

0.6.0 会加载 `.vrm` / glTF 网格与贴图，按原生 blendshape 变形，并用 wgpu 渲染。只有在没有 wgpu 适配器时才回退到 CPU 网格绘制。已获许可的 Cubism 进程可以轮询 `--cubism-out` 写出的 `CubismSnapshot` JSON。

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
- Live2D Cubism SDK 留在本仓库之外，因为它单独授权且不开源
- 仓库许可证：[Apache-2.0](../LICENSE)
