# 通用傀儡抽象协议（UPAP）v1.0

状态：草案  
规范正文：英文 `spec/upap-v1.md`  
本文是对照译本。若与英文冲突，以英文为准。

短名：`upap`  
默认端点：`ws://127.0.0.1:18765/upap/v1`

## 1. 目的

UPAP 让宿主在不知道底层是 Live2D、VRM 还是其他后端的情况下控制虚拟形象。宿主只看到已注册的动作、连续通道、说话状态和事件。适配器把该契约映射到原生参数、骨骼、BlendShape 和动画片段。

协议与语言无关。本仓库的第一份可执行描述使用 Rust。其他实现可以在 Web 上使用 TypeScript，在原生 SDK 需要时使用 C，或使用运行时要求的任何语言。

## 2. 角色

- **Puppet**：适配器端点，持有一个已加载形象并执行控制。
- **Controller**：宿主、调试器或 AI 绑定，发送意图。
- **Runtime**：本地执行器，负责时间轴、混合、仲裁、降级和 idle。

v1 会话包含一个 puppet 和一个或多个 controller。controller 需要声明来源层。

## 3. 传输

- 本机 WebSocket，JSON 文本帧，UTF-8。
- 默认绑定 `127.0.0.1`。
- 路径必须是 `/upap/v1`。
- 二进制帧保留。v1 puppet 必须以 `invalid_message` 拒绝二进制帧。
- 高频 `channel.stream` 为可选能力，v1 仍使用 JSON。

每条消息都是如下信封：

```json
{
  "v": 1,
  "id": "req-1",
  "type": "hello",
  "ts": 0,
  "payload": {}
}
```

- `v` 必须为 `1`。
- `id` 在同一会话中对发送方必须唯一。
- `ts` 为发送方单调毫秒，可以为 `0`。
- 未知字段必须忽略。
- 未知 `type` 必须返回 `error`，错误码为 `unknown_type`。

## 4. 会话

1. Controller 连接并发送 `hello`。
2. Puppet 回复 `welcome`，带上 `sessionId` 和能力清单。
3. Controller 只能使用已声明能力，并遵守降级规则。
4. 任一方可发送 `bye`。断开只结束该 controller 的瞬态控制。最后一个 controller 离开后，puppet 必须回到 idle。
5. Puppet 必须同时接受多个 controller。每个 controller 保持自己的 `source`。仲裁仍按来源优先级，而不是连接顺序。

`hello.version` 必须为 `1.0`。`hello.role` 必须为 `controller`。

`hello.payload`：

```json
{
  "role": "controller",
  "protocol": "upap",
  "version": "1.0",
  "name": "desktop-pet",
  "source": "ai"
}
```

`source` 为 `manual`、`ai` 或 `tracking`，默认 `ai`。

`welcome.payload` 包含 `sessionId`、`puppetId`、`protocol`、`version` 和 `capabilities`。

## 5. 能力清单

```json
{
  "puppet": {
    "id": "demo-live2d",
    "name": "Demo Live2D",
    "backend": "live2d",
    "profiles": ["core", "face", "speech"]
  },
  "actions": [
    {
      "id": "nod",
      "kind": "oneshot",
      "durationMs": 600,
      "channels": ["head.pitch"],
      "title": "Nod",
      "description": "A short nod that usually means agreement or acknowledgement.",
      "aliases": ["yes", "nodding"],
      "intent": ["agree", "acknowledge"],
      "interruptible": true
    }
  ],
  "channels": [
    {
      "id": "head.yaw",
      "min": -30.0,
      "max": 30.0,
      "default": 0.0,
      "unit": "deg",
      "description": "Turn the head left or right."
    }
  ],
  "speech": {
    "states": ["idle", "listening", "thinking", "speaking"],
    "mouth": ["amplitude"]
  },
  "degrade": [
    {
      "from": "eye.left.open",
      "to": "eye.open"
    }
  ],
  "mutexGroups": [
    {
      "id": "mouth.viseme",
      "channels": ["mouth.aa", "mouth.ih", "mouth.ou", "mouth.ee", "mouth.oh"]
    }
  ],
  "extensions": [],
  "derive": { "allowed": true, "channels": [] },
  "localMotion": ["blink", "breath"],
  "streamAck": "none"
}
```

动作应声明 `title`、`description`、`aliases`、`intent` 和 `interruptible`，以便宿主或大模型按语义选择动作。通道应声明 `description`。`derive.allowed` 表示 controller 能否提交派生时间轴。`derive.channels` 为空表示可使用全部已声明通道。`localMotion` 列出形象自己完成的 idle 行为，例如 `blink` 和 `breath`。`streamAck` 为 `ok` 或 `none`。

### 5.1 核心词表

动作：`idle`、`nod`、`shake`、`wave`、`bow`。

表情：`expression.neutral`、`expression.happy`、`expression.sad`、`expression.angry`、`expression.surprised`、`expression.shy`。

通道：`head.yaw`、`head.pitch`、`head.roll`、`eye.left.open`、`eye.right.open`、`eye.open`、`gaze.x`、`gaze.y`、`mouth.open`、`mouth.form`。

可选 viseme 配置通道：`mouth.aa`、`mouth.ih`、`mouth.ou`、`mouth.ee`、`mouth.oh`。无法驱动某个 viseme 的形象应将其降级为 `mouth.open`。

说话状态：`idle`、`listening`、`thinking`、`speaking`。

形象可以缺少任意核心项，但必须声明自己支持什么。扩展必须使用带点号的命名空间，例如 `vendor.live2d.cat_ears`。

形象可以声明 `mutexGroups`。每一组列出不得同时处于活跃状态的通道。

### 5.2 降级

若请求的通道或动作不存在：

1. 若声明了降级规则，运行时必须应用该规则，并发送 `event`，`name=degraded`。
2. 否则请求必须以 `unsupported_capability` 失败。

例如：模型无法单眼眨眼时，`eye.left.open` 降级为 `eye.open`。

## 6. 控制平面

### 6.1 意图平面

- `action.play` `{ "action": "nod", "interrupt": true }`
- `action.stop` `{ "action": "nod" }`，或 `{}` 表示停止当前动作
- `interrupt` `{ "scope": "all" | "actions" | "tracks" | "speech" | "backchannel" }`
- `track.submit` 派生时间轴
- `track.cancel` `{ "trackId": "wink-tilt" }`
- `channel.set` `{ "values": { "head.yaw": 10.0 } }`
- `speech.set` `{ "state": "speaking", "mouthOpen": 0.4, "mouthForm": 0.2 }`
- `speech.set` 还可设置 `listening`、`thinking`、`speaking`、`backchannel`，使聆听与说话可以重叠。

### 6.2 流平面

仅当形象声明 `stream` 配置时，才接受 `channel.stream` `{ "values": { "gaze.x": 0.2 }, "seq": 1, "clockMs": 16 }`。否则必须以 `unsupported_capability` 拒绝。样本可带 `seq` 和 `clockMs`。若 `seq` 不是更新的，或 `clockMs` 早于该连接上一次接受的样本，puppet 必须忽略该样本。若 `streamAck` 为 `none`，成功的流样本不必回复 `ok`。错误仍必须返回 `error`。

## 7. 派生时间轴

```json
{
  "trackId": "wink-tilt",
  "keys": [
    { "tMs": 0, "channel": "eye.left.open", "value": 1.0 },
    { "tMs": 120, "channel": "eye.left.open", "value": 0.0, "ease": "easeInOut" },
    { "tMs": 240, "channel": "eye.left.open", "value": 1.0, "ease": "easeInOut" },
    { "tMs": 0, "channel": "head.roll", "value": 0.0 },
    { "tMs": 200, "channel": "head.roll", "value": 8.0, "ease": "easeOut" },
    { "tMs": 500, "channel": "head.roll", "value": 0.0, "ease": "easeInOut" }
  ]
}
```

规则：

- 若 `derive.allowed` 为 false，`track.submit` 必须以 `unsupported_capability` 失败。
- 关键帧只能引用已声明通道，或按降级规则改写后的通道。
- 关键帧必须使用 `derive` 允许的通道。
- `tMs` 相对时间轴起点。
- `ease` 为 `linear`、`easeIn`、`easeOut` 或 `easeInOut`，默认 `linear`。
- 运行时负责插值、冲突处理，并在时间轴结束后把通道交还给下一活跃层。
- 包括大模型在内的 controller，不必为派生动作逐帧送样。

## 8. 说话

v1 包含说话状态和口型驱动，不传输音频。宿主自行播放音频，并向协议送入口型样本。

- `speech.set` 且 `state=speaking` 时应同时给出 `0.0..=1.0` 的 `mouthOpen`。
- `listening` 与 `speaking` 可以同时为 true。快照中的 `speech` 仍保留旧的互斥状态，优先 speaking，其次 thinking，再次 listening。
- `speaking` 为 false 时仍可送入口型样本。puppet 不得仅因为 `speaking` 变为 false 就复位口型通道。
- `interrupt` 且 `scope=speech` 或 `all` 时，必须把说话状态设为 `idle`，清除说话标志，并把口型通道恢复默认值。
- `interrupt` 且 `scope=backchannel` 时，必须只清除 backchannel 标志，并保持口型通道。
- 口型样本默认走 `tracking` 层，除非 controller 来源更高。

## 9. 仲裁

优先级从高到低：`manual` > `ai` > `tracking` > `idle`。

- 高层对某通道存在活跃写入、动作或时间轴时，占用该通道。
- 低层对已被占用通道的写入会被保存，但不会生效。
- 高层释放通道后，恢复下一活跃层。
- 当 `localMotion` 列出这些行为、且没有更高层占用相关通道时，idle 负责自动眨眼、呼吸和休息姿态。空的 `localMotion` 表示形象不执行这些 idle 行为。

动作和时间轴继承 controller 的 `source`，除非 payload 显式设置 `priority`。

同层互斥组：

- 单次 `channel.set` 或 `channel.stream` 不得同时写入同一互斥组的两个通道。puppet 必须用 `conflict` 拒绝该请求。
- `track.submit` 不得在同一 `tMs` 为同一互斥组的两个通道写关键帧。puppet 必须用 `conflict` 拒绝该请求。
- 同一层上对某个组成员的较新写入，必须释放该层上同组其他成员。
- 分层仲裁之后，如果仍有多个组成员处于活跃状态，运行时必须保留来源更高、其次序号更新的成员，并把其他成员显示为默认值。
- 组外通道的写入不受影响。

## 10. 状态与事件

`state.get` 返回 `state.snapshot`：

```json
{
  "speech": "idle",
  "speechFlags": {
    "listening": false,
    "thinking": false,
    "speaking": false,
    "backchannel": false
  },
  "action": null,
  "tracks": [],
  "channels": { "head.yaw": 0.0, "mouth.open": 0.0 },
  "owners": { "head.yaw": "idle" }
}
```

事件：

- `action.started` / `action.finished` / `action.interrupted`
- `track.started` / `track.finished` / `track.cancelled`
- `speech.changed`
- `degraded`
- `puppet.ready`
- `puppet.changed`

## 11. 错误

```json
{
  "code": "unsupported_capability",
  "message": "channel eye.left.open is not declared",
  "details": { "id": "eye.left.open" }
}
```

错误码：`invalid_message`、`unknown_type`、`session_required`、`unsupported_capability`、`invalid_channel`、`invalid_action`、`conflict`、`rejected`。

## 12. 映射文件

适配器应加载映射文档：

```json
{
  "backend": "live2d",
  "channels": {
    "head.yaw": { "native": "ParamAngleX", "scale": 1.0 }
  },
  "actions": {
    "nod": { "native": "clip.nod" }
  },
  "expressions": {
    "expression.happy": { "native": "exp_happy" }
  }
}
```

映射留在适配器内部。宿主不得依赖原生名称。

已加载形象更换时，运行时必须清除动作、时间轴和口型驱动，回到 idle，替换能力清单，并发出 `puppet.changed`。Controller 必须重新读取能力，不得沿用上一形象的动作名。

## 13. v1 范围外

音频传输、TTS、Inochi2D 参考适配器、局域网发现、多形象同屏、全身表演、官方 MCP 绑定。
