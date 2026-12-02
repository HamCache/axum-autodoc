import { Glob } from "bun";
import { mkdir, rm } from "node:fs/promises";
import { join, relative, resolve } from "node:path";

const repoRoot = resolve(import.meta.dir, "..");
const e2eDir = join(repoRoot, "e2e");
const workDir = join(e2eDir, ".snippets");

const clients = {
  users: { path: resolve(e2eDir, process.env.USERS_CLIENT ?? "api.ts"), file: "users-client.ts" },
  readme: { path: resolve(e2eDir, process.env.README_CLIENT ?? "readme-api.ts"), file: "readme-client.ts" },
} as const;

type ClientName = keyof typeof clients;

type Block = { file: string; line: number; target: ClientName | "unchecked" | null; body: string };

type Snippet = { block: Block; target: ClientName; generated: string; offset: number };

const markers = new Map<string, ClientName | "unchecked">([
  ["<!-- client: users -->", "users"],
  ["<!-- client: readme -->", "readme"],
  ["<!-- unchecked -->", "unchecked"],
]);

const sharedNames = ["token", "signup", "controller", "customFetch", "id"] as const;

const preludeDeclarations: Record<(typeof sharedNames)[number], string> = {
  token: "declare const token: string;",
  signup: "declare const signup: { name: string; email: string };",
  controller: "declare const controller: AbortController;",
  customFetch: "declare const customFetch: typeof fetch;",
  id: "declare const id: string;",
};

const displayPath = (file: string): string => {
  const path = relative(repoRoot, file);
  return path.startsWith("..") ? file : path;
};

const extract = (file: string, source: string): Block[] => {
  const blocks: Block[] = [];
  let previous = "";
  let open: { line: number; target: Block["target"]; body: string[] } | null = null;
  for (const [index, raw] of source.split("\n").entries()) {
    const line = raw.trim();
    if (open === null) {
      if (/^```(ts|typescript)\b/.test(line)) open = { line: index + 2, target: markers.get(previous) ?? null, body: [] };
      if (line.length > 0) previous = line;
      continue;
    }
    if (line === "```") {
      blocks.push({ file, line: open.line, target: open.target, body: open.body.join("\n") });
      open = null;
      previous = "";
      continue;
    }
    open.body.push(raw);
  }
  return blocks;
};

const declares = (body: string, name: string): boolean =>
  new RegExp(`\\b(const|let|var|function|class|type|interface)\\s+${name}\\b`).test(body) ||
  new RegExp(`import\\s[^;]*\\b${name}\\b[^;]*from`).test(body);

const specifierPattern = /(from\s+)"\.\/api(\.ts)?"/g;

const snippetOf = (block: Block, target: ClientName): Snippet => {
  const clientFile = clients[target].file;
  const prelude: string[] = [];
  if (!declares(block.body, "createClient")) prelude.push(`import { createClient } from "./${clientFile}";`);
  for (const name of sharedNames) if (!declares(block.body, name)) prelude.push(preludeDeclarations[name]);
  if (!declares(block.body, "api")) prelude.push('const api = createClient("http://localhost:3000");');
  const body = block.body.replace(specifierPattern, `$1"./${clientFile}"`);
  return { block, target, generated: `${[...prelude, body].join("\n")}\n`, offset: prelude.length };
};

const squash = (text: string): string => text.replace(/\s+/g, "");

const isOkErrBlock = (body: string): boolean => /^\s*type Ok<S extends number/.test(body);

const matchesClientText = (body: string, client: string): boolean => squash(client.replace(/\bexport\s+type\b/g, "type")).includes(squash(body));

const docFiles = async (args: string[]): Promise<string[]> => {
  if (args.length > 0) return args.map((arg) => resolve(arg));
  const found: string[] = [join(repoRoot, "README.md")];
  for await (const entry of new Glob("**/*.md").scan({ cwd: join(repoRoot, "docs") })) {
    if (entry.startsWith("node_modules/") || entry.includes(".vitepress/")) continue;
    found.push(join(repoRoot, "docs", entry));
  }
  return found.sort();
};

const errors: string[] = [];
const snippets: Snippet[] = [];
const clientTexts = new Map<ClientName, string | null>();

const clientText = async (name: ClientName): Promise<string | null> => {
  if (clientTexts.has(name)) return clientTexts.get(name) ?? null;
  const file = Bun.file(clients[name].path);
  const text = (await file.exists()) ? await file.text() : null;
  clientTexts.set(name, text);
  return text;
};

let unchecked = 0;

for (const file of await docFiles(process.argv.slice(2))) {
  const source = await Bun.file(file).text();
  for (const block of extract(file, source)) {
    const where = `${displayPath(file)}:${block.line}`;
    if (block.target === null) {
      errors.push(`${where}: ts block has no marker; put <!-- client: users -->, <!-- client: readme --> or <!-- unchecked --> on the line before it`);
      continue;
    }
    if (block.target === "unchecked") {
      unchecked += 1;
      continue;
    }
    const client = await clientText(block.target);
    if (client === null) {
      errors.push(`${where}: the ${block.target} client is missing at ${displayPath(clients[block.target].path)}`);
      continue;
    }
    if (isOkErrBlock(block.body) && !matchesClientText(block.body, client)) {
      errors.push(`${where}: the Ok and Err types differ from the generated ${block.target} client`);
      continue;
    }
    snippets.push(snippetOf(block, block.target));
  }
}

const names = new Map<string, Snippet>();

if (snippets.length > 0) {
  await rm(workDir, { recursive: true, force: true });
  await mkdir(workDir, { recursive: true });
  try {
    for (const target of new Set(snippets.map((snippet) => snippet.target))) {
      const text = await clientText(target);
      if (text !== null) await Bun.write(join(workDir, clients[target].file), text);
    }
    for (const [index, snippet] of snippets.entries()) {
      const name = `snippet-${index}.ts`;
      names.set(name, snippet);
      await Bun.write(join(workDir, name), snippet.generated);
    }
    await Bun.write(
      join(workDir, "tsconfig.json"),
      JSON.stringify({ extends: "../tsconfig.json", compilerOptions: { noEmit: true }, include: ["*.ts"] }),
    );
    const tsc = Bun.spawn([join(e2eDir, "node_modules", ".bin", "tsc"), "--strict", "--noEmit", "--pretty", "false", "-p", workDir], {
      cwd: e2eDir,
      stdout: "pipe",
      stderr: "pipe",
    });
    const [output, , code] = await Promise.all([new Response(tsc.stdout).text(), new Response(tsc.stderr).text(), tsc.exited]);
    const diagnostic = /^(?<file>[^(\s]+)\((?<line>\d+),\d+\): error (?<code>TS\d+): (?<message>.*)$/;
    for (const line of output.split("\n")) {
      const found = diagnostic.exec(line);
      const groups = found?.groups;
      if (groups === undefined) continue;
      const snippet = names.get(groups["file"]?.split("/").pop() ?? "");
      if (snippet === undefined) {
        errors.push(line);
        continue;
      }
      const inBlock = Number(groups["line"]) - snippet.offset;
      const docLine = snippet.block.line + Math.max(inBlock, 1) - 1;
      errors.push(`${displayPath(snippet.block.file)}:${docLine}: ${groups["code"]} ${groups["message"]}`);
    }
    if (code !== 0 && errors.length === 0) errors.push(`tsc exited ${code}: ${output.trim()}`);
  } finally {
    await rm(workDir, { recursive: true, force: true });
  }
}

for (const error of errors) console.error(error);
console.log(`ts snippets: ${snippets.length} checked, ${unchecked} unchecked, ${errors.length} errors`);
process.exit(errors.length > 0 ? 1 : 0);
