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

const encodeBody = (body: unknown, contentType: string): BodyInit => {
  if (contentType === "application/x-www-form-urlencoded") {
    return appendEntries(new URLSearchParams(), body);
  }
  if (contentType.includes("json")) return JSON.stringify(body);
  if (typeof body === "string" || body instanceof Blob || body instanceof ArrayBuffer) return body;
  return String(body);
};

const segment = (value: unknown): string => encodeURIComponent(String(value));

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
  ): Promise<R> => {
    const shared = typeof config.headers === "function" ? await config.headers() : config.headers;
    const headers = new Headers(shared);
    for (const [key, value] of Object.entries(options?.headers ?? {})) headers.set(key, value);
    const init: RequestInit = { method, headers };
    if (body !== undefined && contentType !== undefined) {
      if (!headers.has("content-type")) headers.set("content-type", contentType);
      init.body = encodeBody(body, contentType);
    }
    const url = `${baseUrl.replace(/\/+$/, "")}${path}${encodeQuery(options?.query)}`;
    const response = await (config.fetch ?? fetch)(url, init);
    const text = await response.text();
    const responseType = response.headers.get("content-type") ?? "";
    const value: unknown =
      text === "" ? null : responseType.includes("json") ? JSON.parse(text) : text;
    const status = response.status;
    const result: Outcome = response.ok
      ? { data: value, error: null, status, response }
      : { data: null, error: { status, value }, status, response };
    return result as R;
  };
