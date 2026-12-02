import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const checker = resolve(import.meta.dir, "check-ts-snippets.ts");
const e2eDir = resolve(import.meta.dir, "..", "e2e");
const clientPresent = existsSync(resolve(e2eDir, process.env.USERS_CLIENT ?? "api.ts"));

if (!clientPresent) {
  console.warn("check-ts-snippets.test.ts: e2e/api.ts is missing, so these tests are skipped; generate it with EXPORT_TS=e2e/api.ts running the users example");
}

type Run = { code: number; stderr: string; stdout: string };

const run = async (file: string): Promise<Run> => {
  const proc = Bun.spawn(["bun", checker, file], { cwd: e2eDir, stdout: "pipe", stderr: "pipe" });
  const [stdout, stderr, code] = await Promise.all([new Response(proc.stdout).text(), new Response(proc.stderr).text(), proc.exited]);
  return { code, stderr, stdout };
};

const fence = "```";

describe.skipIf(!clientPresent)("check-ts-snippets", () => {
  let dir = "";

  beforeAll(async () => {
    dir = await mkdtemp(join(tmpdir(), "check-ts-snippets-"));
  });

  afterAll(async () => {
    await rm(dir, { recursive: true, force: true });
  });

  test("a ts block with no marker exits 1 naming file:line", async () => {
    const file = join(dir, "unmarked.md");
    await writeFile(file, ["# Doc", "", `${fence}ts`, "const a = 1;", fence, ""].join("\n"));

    const result = await run(file);

    expect(result.code).toBe(1);
    expect(result.stderr.split("\n")).toContain(
      `${file}:4: ts block has no marker; put <!-- client: users -->, <!-- client: readme --> or <!-- unchecked --> on the line before it`,
    );
    expect(result.stdout).toContain("1 errors");
  });

  test("a marked block with a type error exits 1 naming the error's file:line", async () => {
    const file = join(dir, "type-error.md");
    await writeFile(file, ["# Doc", "", "<!-- client: users -->", `${fence}ts`, "const ok: number = 1;", 'const n: number = "x";', fence, ""].join("\n"));

    const result = await run(file);

    expect(result.code).toBe(1);
    expect(result.stderr.split("\n").some((line) => line.startsWith(`${file}:6: TS2322 `))).toBe(true);
    expect(result.stdout).toContain("1 checked");
    expect(result.stdout).toContain("1 errors");
  });

  test("a clean marked block exits 0 with no errors", async () => {
    const file = join(dir, "clean.md");
    await writeFile(file, ["# Doc", "", "<!-- client: users -->", `${fence}ts`, "const n: number = 1;", fence, ""].join("\n"));

    const result = await run(file);

    expect(result.stderr).toBe("");
    expect(result.code).toBe(0);
    expect(result.stdout).toContain("1 checked, 0 unchecked, 0 errors");
  });
});
