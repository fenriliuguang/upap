export type Source = "manual" | "ai" | "tracking";

export interface Envelope {
  v: number;
  id: string;
  type: string;
  ts?: number;
  payload: Record<string, unknown>;
}

export type EventHandler = (event: Envelope) => void;

export class UpapClient {
  private ws: WebSocket;
  private seq = 0;
  private pending = new Map<string, { resolve: (value: Envelope) => void; reject: (err: Error) => void }>();
  private eventHandlers: EventHandler[] = [];
  welcome: Envelope | null = null;

  private constructor(ws: WebSocket) {
    this.ws = ws;
    this.ws.addEventListener("message", (event) => {
      const envelope = JSON.parse(String(event.data)) as Envelope;
      if (envelope.type === "event") {
        for (const handler of this.eventHandlers) handler(envelope);
        return;
      }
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

  onEvent(handler: EventHandler): void {
    this.eventHandlers.push(handler);
  }

  request(type: string, payload: Record<string, unknown> = {}): Promise<Envelope> {
    const id = `ts-${++this.seq}`;
    const envelope: Envelope = { v: 1, id, type, payload };
    this.ws.send(JSON.stringify(envelope));
    return new Promise((resolve, reject) => this.pending.set(id, { resolve, reject }));
  }

  play(action: string, interrupt = true): Promise<Envelope> {
    return this.request("action.play", { action, interrupt });
  }

  stop(action?: string): Promise<Envelope> {
    return this.request("action.stop", action ? { action } : {});
  }

  setChannels(values: Record<string, number>): Promise<Envelope> {
    return this.request("channel.set", { values });
  }

  streamChannels(values: Record<string, number>): Promise<Envelope> {
    return this.request("channel.stream", { values });
  }

  speak(state: string, mouthOpen?: number, mouthForm?: number): Promise<Envelope> {
    const payload: Record<string, unknown> = { state };
    if (mouthOpen !== undefined) payload.mouthOpen = mouthOpen;
    if (mouthForm !== undefined) payload.mouthForm = mouthForm;
    return this.request("speech.set", payload);
  }

  interrupt(scope: "all" | "actions" | "tracks" | "speech" = "all"): Promise<Envelope> {
    return this.request("interrupt", { scope });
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
