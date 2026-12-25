# UPAP TypeScript SDK

Thin browser/Node client for the UPAP v1 WebSocket contract.

```ts
import { UpapClient } from "./upap.ts";

const client = await UpapClient.connect("ws://127.0.0.1:18765/upap/v1", "web-host", "ai");
client.onEvent((event) => console.log(event.payload));
await client.play("nod", true);
const state = await client.state();
```

The protocol stays language-agnostic. This SDK is the web binding; the first executable description remains Rust.
