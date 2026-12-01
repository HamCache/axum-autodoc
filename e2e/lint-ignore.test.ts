import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { copyFileSync, existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ignoreEntries } from "./lint-ignore.ts";

const cookieParameters = [
  { name: "a", in: "cookie", style: "cookie", schema: { type: "string" } },
  { name: "q", in: "query", schema: { type: "string" } },
  { name: "r", in: "header", schema: { type: "string" } },
  { name: "b", in: "cookie", style: "cookie", schema: { type: "string" } },
];

const ok = { "200": { description: "ok" } };

const sessionDocument = (openapi: string) => ({
  openapi,
  info: { title: "t", version: "1" },
  paths: { "/session": { get: { parameters: cookieParameters, responses: ok } } },
});

describe("ignoreEntries", () => {
  test("points at cookie styles wherever they sit", () => {
    expect(ignoreEntries(sessionDocument("3.2.0")).struct).toEqual([
      "#/paths/~1session/get/parameters/0/style",
      "#/paths/~1session/get/parameters/3/style",
    ]);
  });

  test("ignores cookie style only under 3.2", () => {
    expect(ignoreEntries(sessionDocument("3.1.0"))).not.toHaveProperty("struct");
  });

  test("ignores operation-2xx for websocket operations", () => {
    const doc = {
      openapi: "3.1.0",
      paths: {
        "/chat": { get: { "x-autodoc-websocket": {}, parameters: [{ name: "x" }], responses: {} } },
        "/plain": { get: { parameters: [{ name: "x" }], responses: ok } },
      },
    };

    expect(ignoreEntries(doc)["operation-2xx-response"]).toEqual(["#/paths/~1chat/get/responses"]);
  });

  test("ignores operation-4xx only for operations nothing can reject", () => {
    const doc = {
      openapi: "3.1.0",
      paths: {
        "/events": { get: { responses: ok } },
        "/search": { get: { parameters: [{ name: "q", in: "query" }], responses: ok } },
      },
    };

    expect(ignoreEntries(doc)["operation-4xx-response"]).toEqual([
      "#/paths/~1events/get/responses",
    ]);
  });

  test("ignores unused components reached only through extensions", () => {
    const doc = {
      openapi: "3.1.0",
      paths: {
        "/events": {
          get: {
            "x-autodoc-item-schema": { $ref: "#/components/schemas/A" },
            "x-autodoc-other": { $ref: "#/components/schemas/B" },
            responses: {
              "200": {
                description: "ok",
                content: { "application/json": { schema: { $ref: "#/components/schemas/B" } } },
              },
            },
          },
        },
      },
      components: { schemas: { A: { type: "string" }, B: { type: "string" } } },
    };

    expect(ignoreEntries(doc)["no-unused-components"]).toEqual(["#/components/schemas/A"]);
  });
});

describe("lint command", () => {
  let dir = "";

  const run = (document: string) =>
    Bun.spawnSync(
      ["bun", join(import.meta.dir, "lint.ts"), document, "--config", join(dir, "redocly.yaml")],
      { cwd: dir, stdout: "pipe", stderr: "pipe" },
    );

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "lint-ignore-"));
    copyFileSync(join(import.meta.dir, "redocly.yaml"), join(dir, "redocly.yaml"));
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  test("lint fails on a missing or broken document", () => {
    const missing = run("openapi.json");

    expect(missing.exitCode).toBe(1);
    expect(missing.stderr.toString()).toContain("openapi.json");

    writeFileSync(join(dir, "openapi.json"), "not json");
    const broken = run("openapi.json");

    expect(broken.exitCode).toBe(1);
    expect(broken.stderr.toString()).toContain("openapi.json");
    expect(existsSync(join(dir, ".redocly.lint-ignore.yaml"))).toBe(false);
  });

  test("lint fails on any warning", () => {
    const doc = {
      openapi: "3.1.0",
      info: { title: "t", version: "1", license: { name: "MIT", identifier: "MIT" } },
      servers: [{ url: "http://localhost:3000" }],
      security: [],
      paths: {
        "/things": {
          get: {
            summary: "list",
            parameters: [{ name: "q", in: "query", schema: { type: "string" } }],
            responses: { "200": { description: "ok" }, "4XX": { description: "bad" } },
          },
        },
      },
    };
    writeFileSync(join(dir, "openapi.json"), JSON.stringify(doc));
    const result = run("openapi.json");

    expect(result.stdout.toString()).toContain("operationId");
    expect(result.exitCode).toBe(1);
  }, 60_000);
});
