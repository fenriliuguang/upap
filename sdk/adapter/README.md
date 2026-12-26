# UPAP adapter SDK

Helpers for third-party backends. Hosts still speak only UPAP actions and channels.

```rust
use upap_adapter_sdk::{face_capabilities, MappedPuppet, Mapping};
use upap_runtime::Runtime;

let mapping = Mapping::from_path("mapping.json")?;
let capabilities = face_capabilities("demo-custom", "Demo Custom", "custom", true, true);
let runtime = Runtime::new(Box::new(MappedPuppet::new(capabilities, mapping)));
```

- `Mapping` loads the v1 mapping document, including optional `scale` and `bias`.
- `face_capabilities` builds a core face capability list, degrade rules, and viseme mutex groups.
- `MappedPuppet` implements `PuppetBackend` for software puppets.
- Live2D and VRM keep their model inspectors and native special cases, and reuse this mapping type.

Cubism SDK files stay outside this repository. A licensed Cubism runtime can implement `upap_adapter_live2d::CubismSink`, poll the JSON sidecar written by the desktop-pet host, or supply Cubism Core to `upap-cubism`.
