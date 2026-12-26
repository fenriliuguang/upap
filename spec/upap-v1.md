# Universal Puppetry Abstraction Protocol (UPAP) v1.0

Status: draft  
Canonical language: English  
Chinese companion: `spec/upap-v1.zh-CN.md`

Short name: `upap`  
Default endpoint: `ws://127.0.0.1:18765/upap/v1`

## 1. Purpose

UPAP lets a host control a virtual puppet without knowing whether the backend is Live2D, VRM, or another implementation. The host sees registered actions, continuous channels, speech state, and events. Adapters map that contract onto native parameters, bones, blendshapes, and clips.

The protocol is language-agnostic. This repository's first executable description is Rust. Other implementations may use TypeScript on the web, C where a native SDK requires it, or any language required by a runtime.

## 2. Roles

- **Puppet**: adapter endpoint that owns one loaded avatar and executes control.
- **Controller**: host, debugger, or AI binding that sends intent.
- **Runtime**: local executor that owns timelines, blending, arbitration, degradation, and idle.

A v1 session has one puppet and one or more controllers. Controllers declare a source layer.

## 3. Transport

- Local WebSocket, JSON text frames, UTF-8.
- Bind to `127.0.0.1` by default.
- Path MUST be `/upap/v1`.
- Binary frames are reserved. A v1 puppet MUST reject a binary frame with `invalid_message`.
- High-rate `channel.stream` is optional and still JSON in v1.

Every message is an envelope:

```json
{
  "v": 1,
  "id": "req-1",
  "type": "hello",
  "ts": 0,
  "payload": {}
}
```

- `v` MUST be `1`.
- `id` MUST be unique for the sender within the session.
- `ts` is sender monotonic milliseconds and MAY be `0`.
- Unknown fields MUST be ignored.
- Unknown `type` MUST produce `error` with code `unknown_type`.

## 4. Session

1. Controller connects and sends `hello`.
2. Puppet replies `welcome` with `sessionId` and capabilities.
3. Controller MUST use only declared capabilities, after degradation rules.
4. Either side MAY send `bye`. Disconnect ends that controller's transient control. When the last controller leaves, the puppet MUST return to idle.
5. A puppet MUST accept more than one controller at the same time. Each controller keeps its own `source`. Arbitration still follows source priority, not connection order.

`hello.version` MUST be `1.0`. `hello.role` MUST be `controller`.

`hello.payload`:

```json
{
  "role": "controller",
  "protocol": "upap",
  "version": "1.0",
  "name": "desktop-pet",
  "source": "ai"
}
```

`source` is `manual`, `ai`, or `tracking`. Default is `ai`.

`welcome.payload` includes `sessionId`, `puppetId`, `protocol`, `version`, and `capabilities`.

## 5. Capabilities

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

Actions SHOULD declare `title`, `description`, `aliases`, `intent`, and `interruptible` so a host or language model can choose an action by meaning. Channels SHOULD declare `description`. `derive.allowed` tells a controller whether it may submit derived tracks. An empty `derive.channels` list means every declared channel may be used. `localMotion` lists idle behaviours the puppet performs itself, such as `blink` and `breath`. `streamAck` is `ok` or `none`.

### 5.1 Core vocabulary

Actions: `idle`, `nod`, `shake`, `wave`, `bow`.

Expressions: `expression.neutral`, `expression.happy`, `expression.sad`, `expression.angry`, `expression.surprised`, `expression.shy`.

Channels: `head.yaw`, `head.pitch`, `head.roll`, `eye.left.open`, `eye.right.open`, `eye.open`, `gaze.x`, `gaze.y`, `mouth.open`, `mouth.form`.

Optional viseme profile channels: `mouth.aa`, `mouth.ih`, `mouth.ou`, `mouth.ee`, `mouth.oh`. A puppet that cannot drive a viseme SHOULD degrade it to `mouth.open`.

Speech states: `idle`, `listening`, `thinking`, `speaking`.

A puppet MAY omit any core item. A puppet MUST declare what it supports. Extensions MUST use a dotted namespace such as `vendor.live2d.cat_ears`.

A puppet MAY declare `mutexGroups`. Each group lists channels that MUST NOT be active together.

### 5.2 Degradation

If a requested channel or action is absent:

1. If a declared degrade rule exists, the runtime MUST apply it and emit `event` with `name=degraded`.
2. Otherwise the request MUST fail with `unsupported_capability`.

Example: `eye.left.open` degrades to `eye.open` when the model cannot blink one eye.

## 6. Control planes

### 6.1 Intent plane

- `action.play` `{ "action": "nod", "interrupt": true }`
- `action.stop` `{ "action": "nod" }` or `{}` to stop the current action
- `interrupt` `{ "scope": "all" | "actions" | "tracks" | "speech" | "backchannel" }`
- `track.submit` derived timeline
- `track.cancel` `{ "trackId": "wink-tilt" }`
- `channel.set` `{ "values": { "head.yaw": 10.0 } }`
- `speech.set` `{ "state": "speaking", "mouthOpen": 0.4, "mouthForm": 0.2 }`
- `speech.set` MAY also set `listening`, `thinking`, `speaking`, and `backchannel` flags so listening and speaking can overlap.

### 6.2 Stream plane

`channel.stream` `{ "values": { "gaze.x": 0.2 }, "seq": 1, "clockMs": 16 }` is accepted only when the puppet declares profile `stream`. Otherwise the puppet MUST reject with `unsupported_capability`. Samples MAY carry `seq` and `clockMs`. A puppet MUST ignore a sample whose `seq` is not newer, or whose `clockMs` is older than the last accepted sample on that connection. If `streamAck` is `none`, a successful stream sample MUST NOT require an `ok` reply. Errors MUST still return `error`.

## 7. Derived tracks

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

Rules:

- If `derive.allowed` is false, `track.submit` MUST fail with `unsupported_capability`.
- Keys MUST reference declared channels, or channels rewritten by degrade rules.
- Keys MUST use channels allowed by `derive`.
- `tMs` is relative to track start.
- `ease` is `linear`, `easeIn`, `easeOut`, or `easeInOut`. Default is `linear`.
- The runtime interpolates, resolves conflicts, and returns channels to the next active layer when the track ends.
- Controllers, including language models, MUST NOT be required to sample every frame for derived motion.

## 8. Speech

v1 carries speech state and mouth drive. It does not carry audio. The host plays audio and feeds mouth samples.

- `speech.set` with `state=speaking` SHOULD be accompanied by `mouthOpen` in `0.0..=1.0`.
- `listening` and `speaking` MAY be true at the same time. `speech` in the snapshot remains the legacy exclusive state, preferring speaking, then thinking, then listening.
- Mouth samples MAY be sent while `speaking` is false. A puppet MUST NOT reset mouth channels merely because `speaking` became false.
- `interrupt` with `scope=speech` or `all` MUST set speech to `idle`, clear speech flags, and mouth channels to default.
- `interrupt` with `scope=backchannel` MUST clear only the backchannel flag and MUST keep mouth channels.
- Lip-sync samples use the `tracking` layer unless the controller source is higher.

## 9. Arbitration

Priority, highest first: `manual` > `ai` > `tracking` > `idle`.

- A higher layer owns a channel while it has an active write, action, or track affecting that channel.
- Lower-layer writes to an owned channel are stored but not applied.
- When the higher layer releases the channel, the next active layer is restored.
- Idle owns automatic blink, breath, and rest pose when those behaviours are listed in `localMotion` and no higher layer claims those channels. An empty `localMotion` list means the puppet does not perform those idle behaviours.

Actions and tracks inherit the controller `source` unless the payload sets `priority`.

Same-layer mutex groups:

- A single `channel.set` or `channel.stream` request MUST NOT write two channels from the same mutex group. The puppet MUST reject that request with `conflict`.
- A `track.submit` MUST NOT key two channels from the same mutex group at the same `tMs`. The puppet MUST reject that request with `conflict`.
- A later write to one group member on a layer MUST release the other members of that group on the same layer.
- After layered arbitration, if more than one group member is still active, the runtime MUST keep the member with the highest source, then the later sequence, and MUST show the other members at their defaults.
- Writes to channels outside the group are unchanged.

## 10. State and events

`state.get` returns `state.snapshot`:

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

Events:

- `action.started` / `action.finished` / `action.interrupted`
- `track.started` / `track.finished` / `track.cancelled`
- `speech.changed`
- `degraded`
- `puppet.ready`
- `puppet.changed`

## 11. Errors

```json
{
  "code": "unsupported_capability",
  "message": "channel eye.left.open is not declared",
  "details": { "id": "eye.left.open" }
}
```

Codes: `invalid_message`, `unknown_type`, `session_required`, `unsupported_capability`, `invalid_channel`, `invalid_action`, `conflict`, `rejected`.

## 12. Mapping files

Adapters SHOULD load a mapping document:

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

The mapping stays inside the adapter. Hosts MUST NOT need native names.

When the loaded puppet changes, the runtime MUST clear actions, tracks, and mouth drive, return to idle, replace capabilities, and emit `puppet.changed`. Controllers MUST read capabilities again and MUST NOT reuse action names from the previous puppet.

## 13. Out of scope for v1

Audio transport, TTS, Inochi2D reference adapter, LAN discovery, multi-puppet scenes, full-body performance, official MCP binding.
