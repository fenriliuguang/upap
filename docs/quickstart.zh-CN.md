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

浏览器访问 `http://127.0.0.1:18766/`，先连接，再点头、微笑、说话、侧头眨眼和打断。

协议地址：`ws://127.0.0.1:18765/upap/v1`
