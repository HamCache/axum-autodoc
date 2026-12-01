export type Ok<S extends number, T> = {
  data: T;
  error: null;
  status: S;
  headers: Headers;
  response: Response;
};

export type Err<S extends number, E> = {
  data: null;
  error: { status: S; value: E };
  status: S;
  headers: Headers;
  response: Response;
};

export type RequestHeaders = Record<string, string>;

export type Fetcher = (input: string, init?: RequestInit) => Promise<Response>;

export type HeaderSource =
  | RequestHeaders
  | ((path: string, options: RequestInit) => RequestHeaders | void | Promise<RequestHeaders | void>);

export type RequestHook = (path: string, options: RequestInit) => RequestInit | void | Promise<RequestInit | void>;

export type ResponseHook = (response: Response) => unknown;

export type ClientConfig<Parse extends boolean = true> = {
  headers?: HeaderSource | HeaderSource[];
  fetch?: RequestInit;
  fetcher?: Fetcher;
  onRequest?: RequestHook | RequestHook[];
  onResponse?: ResponseHook | ResponseHook[];
  throwHttpError?: boolean;
  parseDate?: Parse;
};

export class HttpError extends Error {
  constructor(
    readonly status: number,
    readonly value: unknown,
    readonly response: Response,
  ) {
    super(`HTTP ${status}`);
    this.name = "HttpError";
  }
}

type Primitive = string | number | boolean | bigint | symbol | null | undefined;

export type Plain<T> = T extends Date
  ? string
  : T extends Primitive | Blob | ArrayBuffer
    ? T
    : T extends AsyncIterable<infer Item>
      ? AsyncIterable<Plain<Item>>
      : T extends object
        ? { [K in keyof T]: Plain<T[K]> }
        : T;

export type Input<T> = T extends Date
  ? Date | string
  : T extends Primitive | Blob | ArrayBuffer
    ? T
    : T extends object
      ? { [K in keyof T]: Input<T[K]> }
      : T;

type Revised<R, Parse extends boolean> = [Parse] extends [false]
  ? R extends Ok<infer S extends number, infer D>
    ? Ok<S, Plain<D>>
    : R extends Err<infer S extends number, infer E>
      ? Err<S, Plain<E>>
      : R
  : R;

type Resolved<F> = F extends (...args: never[]) => Promise<infer R> ? R : never;

export type Data<F> = Resolved<F> extends infer R ? (R extends { error: null; data: infer D } ? D : never) : never;

export type ErrorOf<F> = Resolved<F> extends infer R ? (R extends { data: null; error: infer E } ? E : never) : never;

export type Reviver = (value: unknown) => unknown;

export type Revivers = { [status: number]: Reviver; default?: Reviver };

type SendOptions = { query?: Record<string, unknown>; headers?: RequestHeaders; fetch?: RequestInit };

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

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const scalar = (item: unknown): string =>
  item instanceof Date
    ? item.toISOString()
    : typeof item === "object"
      ? JSON.stringify(item)
      : String(item);

export const reviveDate: Reviver = (value) => {
  if (typeof value !== "string") return value;
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? value : date;
};

export const reviveObject =
  (fields: Record<string, Reviver>): Reviver =>
  (value) => {
    if (!isRecord(value)) return value;
    for (const [key, revive] of Object.entries(fields)) {
      if (key in value) value[key] = revive(value[key]);
    }
    return value;
  };

export const reviveRecord =
  (item: Reviver): Reviver =>
  (value) => {
    if (!isRecord(value)) return value;
    for (const key of Object.keys(value)) value[key] = item(value[key]);
    return value;
  };

export const reviveArray =
  (item: Reviver): Reviver =>
  (value) => (Array.isArray(value) ? value.map(item) : value);

export const reviveTuple =
  (items: (Reviver | undefined)[]): Reviver =>
  (value) =>
    Array.isArray(value) ? value.map((entry, index) => items[index]?.(entry) ?? entry) : value;

export const reviveAll =
  (revivers: Reviver[]): Reviver =>
  (value) =>
    revivers.reduce((current, revive) => revive(current), value);

export type Variant = { consts: Record<string, unknown>; keys: string[]; revive: Reviver | undefined };

export const reviveVariants =
  (variants: Variant[], shared: Reviver | undefined, others: Reviver | undefined): Reviver =>
  (value) => {
    if (!isRecord(value)) return others === undefined ? value : others(value);
    const matches = variants.filter(
      (variant) =>
        variant.keys.every((key) => key in value) &&
        Object.entries(variant.consts).every(([key, expected]) => value[key] === expected),
    );
    const [only, ...rest] = matches;
    const revive = only !== undefined && rest.length === 0 ? only.revive : shared;
    return revive === undefined ? value : revive(value);
  };

export const resolveBaseUrl = (host: string): string => {
  if (/^[a-z][a-z0-9+.-]*:\/\//i.test(host) || host.startsWith("/")) return host;
  const name = host.split(/[/:?#]/, 1)[0] ?? host;
  return `${name === "localhost" || name === "127.0.0.1" ? "http" : "https"}://${host}`;
};

const appendEntries = (params: URLSearchParams, source: unknown): URLSearchParams => {
  if (typeof source !== "object" || source === null) return params;
  for (const [key, value] of Object.entries(source)) {
    if (value === undefined || value === null) continue;
    const values: unknown[] = Array.isArray(value) ? value : [value];
    for (const item of values) {
      params.append(key, scalar(item));
    }
  }
  return params;
};

const encodeQuery = (query: Record<string, unknown> | undefined): string => {
  const text = appendEntries(new URLSearchParams(), query).toString();
  return text ? `?${text}` : "";
};

const formValue = (item: unknown): string | Blob =>
  item instanceof Blob ? item : scalar(item);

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

export const segment = (value: unknown): string => encodeURIComponent(scalar(value));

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
  revive: Reviver | undefined,
): AsyncGenerator<unknown, void, undefined> {
  for await (const data of eventData(body)) {
    if (mode === "json") {
      if (data !== "") {
        const item: unknown = JSON.parse(data);
        yield revive === undefined ? item : revive(item);
      }
    } else {
      yield data;
    }
  }
};

export const openSocket = <Send, Receive>(
  baseUrl: string,
  path: string,
  options?: SocketOptions,
  revive?: Reviver,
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
    const parsed: unknown = JSON.parse(String(event.data));
    // The generated call site fixes Receive to the schema's message; the runtime value has that shape.
    const message = (revive === undefined ? parsed : revive(parsed)) as Receive;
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

export const callable = <F extends (...args: never[]) => unknown, M extends object>(
  call: F,
  members: M,
): F & M => {
  for (const [key, value] of Object.entries(members)) {
    Object.defineProperty(call, key, { value, enumerable: true, configurable: true, writable: true });
  }
  return call as F & M;
};

const asList = <T>(value: T | T[] | undefined): T[] =>
  value === undefined ? [] : Array.isArray(value) ? value : [value];

const mergeHeaders = (target: Headers, source: HeadersInit | undefined): void => {
  if (source === undefined) return;
  new Headers(source).forEach((value, key) => target.set(key, value));
};

export const createSender =
  <Parse extends boolean>(baseUrl: string, config: ClientConfig<Parse>) =>
  async <R extends Outcome>(
    method: string,
    path: string,
    body: unknown,
    contentType: string | undefined,
    options?: SendOptions,
    events?: EventMode,
    revivers?: Revivers,
  ): Promise<Revised<R, Parse>> => {
    const { headers: callFetchHeaders, ...callFetch } = options?.fetch ?? {};
    const draft: RequestInit = { ...config.fetch, method, ...callFetch };
    const headers = new Headers();
    mergeHeaders(headers, config.fetch?.headers);
    mergeHeaders(headers, callFetchHeaders);
    for (const source of asList(config.headers)) {
      mergeHeaders(headers, typeof source === "function" ? await source(path, draft) ?? undefined : source);
    }
    mergeHeaders(headers, options?.headers);
    let init: RequestInit = { ...draft, headers };
    if (body !== undefined && contentType !== undefined) {
      if (!headers.has("content-type") && !contentType.startsWith("multipart/form-data")) {
        headers.set("content-type", contentType);
      }
      init.body = encodeBody(body, contentType);
    }
    for (const hook of asList(config.onRequest)) {
      const patch = await hook(path, init);
      if (patch === undefined || patch === null) continue;
      mergeHeaders(headers, patch.headers);
      init = { ...init, ...patch, headers };
    }
    const url = `${baseUrl.replace(/\/+$/, "")}${path}${encodeQuery(options?.query)}`;
    const response = await (config.fetcher ?? fetch)(url, init);
    const status = response.status;
    // The generated call site fixes R to the schema's outcomes; the runtime value has that shape.
    const typed = (outcome: Outcome): Revised<R, Parse> => outcome as never;
    for (const hook of asList(config.onResponse)) {
      const supplied = await hook(response.clone());
      if (supplied !== undefined && supplied !== null) {
        return typed({ data: supplied, error: null, status, headers: response.headers, response });
      }
    }
    const revive = config.parseDate === false ? undefined : (revivers?.[status] ?? revivers?.default);
    const responseType = response.headers.get("content-type") ?? "";
    if (response.ok && events !== undefined && responseType.includes("text/event-stream")) {
      return typed({
        data: eventValues(response.body, events, revive),
        error: null,
        status,
        headers: response.headers,
        response,
      });
    }
    const text = await response.text();
    const parsed: unknown =
      text === "" ? null : responseType.includes("json") ? JSON.parse(text) : text;
    const value = revive === undefined ? parsed : revive(parsed);
    if (!response.ok && config.throwHttpError === true) throw new HttpError(status, value, response);
    return typed(
      response.ok
        ? { data: value, error: null, status, headers: response.headers, response }
        : { data: null, error: { status, value }, status, headers: response.headers, response },
    );
  };
