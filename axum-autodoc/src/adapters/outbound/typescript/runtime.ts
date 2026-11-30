export type Ok<S extends number, T> = { data: T; error: null; status: S; response: Response };

export type Err<S extends number, E> = {
  data: null;
  error: { status: S; value: E };
  status: S;
  response: Response;
};

export type RequestHeaders = Record<string, string>;

export type ClientConfig = {
  fetch?: typeof fetch;
  headers?: RequestHeaders | (() => RequestHeaders | Promise<RequestHeaders>);
};

type SendOptions = { query?: Record<string, unknown>; headers?: RequestHeaders };

type SocketOptions = { query?: Record<string, unknown> };

type EventMode = "json" | "text";

export type Socket<Send, Receive> = {
  send(message: Send): void;
  on<K extends keyof SocketEvents<Receive>>(
    event: K,
    listener: (payload: SocketEvents<Receive>[K]) => void,
  ): Socket<Send, Receive>;
  close(code?: number, reason?: string): void;
};

type SocketEvents<Receive> = {
  message: Receive;
  open: Event;
  close: CloseEvent;
  error: Event;
};

type Outcome = Ok<number, unknown> | Err<number, unknown>;

const appendEntries = (params: URLSearchParams, source: unknown): URLSearchParams => {
  if (typeof source !== "object" || source === null) return params;
  for (const [key, value] of Object.entries(source)) {
    if (value === undefined || value === null) continue;
    const values: unknown[] = Array.isArray(value) ? value : [value];
    for (const item of values) {
      params.append(key, typeof item === "object" ? JSON.stringify(item) : String(item));
    }
  }
  return params;
};

const encodeQuery = (query: Record<string, unknown> | undefined): string => {
  const text = appendEntries(new URLSearchParams(), query).toString();
  return text ? `?${text}` : "";
};

const formValue = (item: unknown): string | Blob =>
  item instanceof Blob ? item : typeof item === "object" ? JSON.stringify(item) : String(item);

const encodeForm = (body: unknown): FormData => {
  const form = new FormData();
  if (typeof body !== "object" || body === null) return form;
  for (const [key, value] of Object.entries(body)) {
    if (value === undefined || value === null) continue;
    const values: unknown[] = Array.isArray(value) ? value : [value];
    for (const item of values) form.append(key, formValue(item));
  }
  return form;
};

const encodeBody = (body: unknown, contentType: string): BodyInit => {
  if (contentType.startsWith("multipart/form-data")) return encodeForm(body);
  if (contentType === "application/x-www-form-urlencoded") {
    return appendEntries(new URLSearchParams(), body);
  }
  if (contentType.includes("json")) return JSON.stringify(body);
  if (typeof body === "string" || body instanceof Blob || body instanceof ArrayBuffer) return body;
  return String(body);
};

const segment = (value: unknown): string => encodeURIComponent(String(value));

const eventData = async function* (
  body: ReadableStream<Uint8Array> | null,
): AsyncGenerator<string, void, undefined> {
  if (body === null) return;
  const reader = body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  let data = "";
  try {
    for (;;) {
      const chunk = await reader.read();
      if (chunk.done) return;
      buffer += decoder.decode(chunk.value, { stream: true });
      const held = buffer.endsWith("\r") ? "\r" : "";
      const lines = buffer.slice(0, buffer.length - held.length).split(/\r\n|\n|\r/);
      buffer = (lines.pop() ?? "") + held;
      for (const line of lines) {
        if (line === "") {
          if (data !== "") yield data.slice(0, -1);
          data = "";
          continue;
        }
        if (line.startsWith(":")) continue;
        const colon = line.indexOf(":");
        const field = colon === -1 ? line : line.slice(0, colon);
        if (field !== "data") continue;
        const rest = colon === -1 ? "" : line.slice(colon + 1);
        data += `${rest.startsWith(" ") ? rest.slice(1) : rest}\n`;
      }
    }
  } finally {
    await reader.cancel().catch(() => undefined);
  }
};

const eventValues = async function* (
  body: ReadableStream<Uint8Array> | null,
  mode: EventMode,
): AsyncGenerator<unknown, void, undefined> {
  for await (const data of eventData(body)) {
    if (mode === "json") {
      if (data !== "") yield JSON.parse(data);
    } else {
      yield data;
    }
  }
};

const openSocket = <Send, Receive>(
  baseUrl: string,
  path: string,
  options?: SocketOptions,
): Socket<Send, Receive> => {
  const url = `${baseUrl.replace(/\/+$/, "").replace(/^http/, "ws")}${path}${encodeQuery(options?.query)}`;
  const socket = new WebSocket(url);
  const pending: string[] = [];
  const handlers: { [K in keyof SocketEvents<Receive>]: Set<(payload: SocketEvents<Receive>[K]) => void> } = {
    message: new Set(),
    open: new Set(),
    close: new Set(),
    error: new Set(),
  };
  socket.addEventListener("open", (event) => {
    for (const text of pending.splice(0)) socket.send(text);
    for (const handler of handlers.open) handler(event);
  });
  socket.addEventListener("message", (event) => {
    const message = JSON.parse(String(event.data));
    for (const handler of handlers.message) handler(message);
  });
  socket.addEventListener("close", (event) => {
    for (const handler of handlers.close) handler(event);
  });
  socket.addEventListener("error", (event) => {
    for (const handler of handlers.error) handler(event);
  });
  const api: Socket<Send, Receive> = {
    send: (message) => {
      const text = JSON.stringify(message);
      if (socket.readyState === WebSocket.CONNECTING) pending.push(text);
      else socket.send(text);
    },
    on: (event, listener) => {
      handlers[event].add(listener);
      return api;
    },
    close: (code, reason) => socket.close(code, reason),
  };
  return api;
};

const callable = <F extends (...args: never[]) => unknown, M extends object>(
  call: F,
  members: M,
): F & M => {
  for (const [key, value] of Object.entries(members)) {
    Object.defineProperty(call, key, { value, enumerable: true, configurable: true, writable: true });
  }
  return call as F & M;
};

const createSender =
  (baseUrl: string, config: ClientConfig) =>
  async <R extends Outcome>(
    method: string,
    path: string,
    body: unknown,
    contentType: string | undefined,
    options?: SendOptions,
    events?: EventMode,
  ): Promise<R> => {
    const shared = typeof config.headers === "function" ? await config.headers() : config.headers;
    const headers = new Headers(shared);
    for (const [key, value] of Object.entries(options?.headers ?? {})) headers.set(key, value);
    const init: RequestInit = { method, headers };
    if (body !== undefined && contentType !== undefined) {
      if (!headers.has("content-type") && !contentType.startsWith("multipart/form-data")) {
        headers.set("content-type", contentType);
      }
      init.body = encodeBody(body, contentType);
    }
    const url = `${baseUrl.replace(/\/+$/, "")}${path}${encodeQuery(options?.query)}`;
    const response = await (config.fetch ?? fetch)(url, init);
    const responseType = response.headers.get("content-type") ?? "";
    if (response.ok && events !== undefined && responseType.includes("text/event-stream")) {
      const stream: Outcome = {
        data: eventValues(response.body, events),
        error: null,
        status: response.status,
        response,
      };
      return stream as R;
    }
    const text = await response.text();
    const value: unknown =
      text === "" ? null : responseType.includes("json") ? JSON.parse(text) : text;
    const status = response.status;
    const result: Outcome = response.ok
      ? { data: value, error: null, status, response }
      : { data: null, error: { status, value }, status, response };
    return result as R;
  };
