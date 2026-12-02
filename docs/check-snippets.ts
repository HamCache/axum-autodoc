import { Glob } from "bun";
import { join, relative } from "node:path";

const docsDir = import.meta.dir;
const examplesDir = join(docsDir, "..", "axum-autodoc", "examples");
const skipMarker = "<!-- unchecked -->";

type Snippet = { file: string; line: number; chunks: string[][] };

const normalize = (text: string): string[] =>
  text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line.length > 0);

const squash = (text: string): string => text.replace(/[\s,]+/g, "");

const appearsInOrder = (needle: string[], haystack: string): boolean => {
  let position = 0;
  for (const line of needle) {
    const found = haystack.indexOf(squash(line), position);
    if (found === -1) return false;
    position = found + squash(line).length;
  }
  return true;
};

const collect = async (pattern: string, cwd: string): Promise<string[]> => {
  const files: string[] = [];
  for await (const file of new Glob(pattern).scan({ cwd })) files.push(join(cwd, file));
  return files.sort();
};

const extract = (file: string, source: string): Snippet[] => {
  const snippets: Snippet[] = [];
  const lines = source.split("\n");
  let open: { start: number; body: string[] } | null = null;
  let previous = "";
  for (const [index, line] of lines.entries()) {
    if (open === null) {
      if (/^```rust\b/.test(line.trim()) && previous !== skipMarker) open = { start: index + 1, body: [] };
      if (line.trim().length > 0) previous = line.trim();
      continue;
    }
    if (line.trim() === "```") {
      const chunks = open.body.join("\n").split(/\n\s*\n/).map(normalize).filter((chunk) => chunk.length > 0);
      snippets.push({ file, line: open.start, chunks });
      open = null;
      previous = "";
      continue;
    }
    open.body.push(line);
  }
  return snippets;
};

const corpus = await Promise.all(
  (await collect("**/*.rs", examplesDir)).map(async (file) => squash(await Bun.file(file).text())),
);

const readme = join(docsDir, "..", "README.md");
const pages = [
  ...(await collect("**/*.md", docsDir)).filter((file) => !file.includes("node_modules")),
  readme,
];
const snippets = (await Promise.all(pages.map(async (file) => extract(file, await Bun.file(file).text())))).flat();
const failures = snippets.filter(
  (snippet) => !snippet.chunks.every((chunk) => corpus.some((source) => appearsInOrder(chunk, source))),
);

for (const failure of failures) {
  console.error(`${relative(docsDir, failure.file)}:${failure.line} is not taken from axum-autodoc/examples`);
}
console.log(`${snippets.length - failures.length}/${snippets.length} Rust snippets match the compiled examples`);
process.exit(failures.length === 0 ? 0 : 1);
