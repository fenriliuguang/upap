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
```

The host never sends `ParamAngleX` or `Blink_L`. Those names exist only in adapter mapping files.

Cubism and other closed runtimes can bind later through the adapter's native snapshot. The protocol does not depend on them.

When a model file is supplied, adapters declare only the channels that file can actually drive. Missing split-eye or action names degrade when a rule exists.
