export type Source = "manual" | "ai" | "tracking";

export interface Envelope {
  v: number;
  id: string;
  type: string;
  ts?: number;
  payload: Record<string, unknown>;
}

export class UpapClient {
  private ws: WebSocket;
  private seq = 0;
  private pending = new Map<string, { resolve: (value: Envelope) => void; reject: (err: Error) => void }>();
  welcome: Envelope | null = null;

  private constructor(ws: WebSocket) {
    this.ws = ws;
    this.ws.addEventListener("message", (event) => {
      const envelope = JSON.parse(String(event.data)) as Envelope;
      if (envelope.type === "event") return;
      const waiter = this.pending.get(envelope.id);
      if (!waiter) return;
      this.pending.delete(envelope.id);
      if (envelope.type === "error") waiter.reject(new Error(JSON.stringify(envelope.payload)));
      else waiter.resolve(envelope);
    });
  }

  static async connect(url: string, name = "web-host", source: Source = "ai"): Promise<UpapClient> {
    const ws = new WebSocket(url);
    await new Promise<void>((resolve, reject) => {
      ws.addEventListener("open", () => resolve());
      ws.addEventListener("error", () => reject(new Error(`connect failed: ${url}`)));
    });
    const client = new UpapClient(ws);
    client.welcome = await client.request("hello", {
      role: "controller",
      protocol: "upap",
      version: "1.0",
      name,
      source,
    });
    return client;
  }

  request(type: string, payload: Record<string, unknown> = {}): Promise<Envelope> {
    const id = `ts-${++this.seq}`;
    const envelope: Envelope = { v: 1, id, type, payload };
    this.ws.send(JSON.stringify(envelope));
    return new Promise((resolve, reject) => this.pending.set(id, { resolve, reject }));
  }

  state(): Promise<Envelope> {
    return this.request("state.get");
  }

  async close(): Promise<void> {
    try {
      await this.request("bye");
    } finally {
      this.ws.close();
    }
  }
}
