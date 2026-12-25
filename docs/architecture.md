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

When a model file is supplied, adapters declare only the channels and expressions that file can actually drive. Missing split-eye, viseme, or action names degrade when a rule exists.

Same-layer mutex groups keep exclusive channels, such as visemes, from staying active together. A later write wins on that layer; a single request that names two members of the same group is rejected with `conflict`.

Third-party backends can use the adapter SDK in `sdk/adapter` for mapping files, capability helpers, and a mapped software puppet.

`upap-debug` is the local controller debugger. Hosts and future AI bindings can also read `capability_tools()` instead of inventing engine-specific commands. Official MCP binding stays out of v1.
