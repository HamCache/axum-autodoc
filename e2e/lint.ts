import { dirname, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { ignoreEntries, isRecord, renderIgnoreFile } from "./lint-ignore.ts";

function fail(message: string): never {
  console.error(message);
  process.exit(1);
}

const args = process.argv.slice(2);
const configFlag = args.indexOf("--config");
const configArg = configFlag === -1 ? undefined : args[configFlag + 1];
const configValueIndex = configFlag === -1 ? -1 : configFlag + 1;
const documentArg = args.find((arg, index) => !arg.startsWith("--") && index !== configValueIndex);

if (documentArg === undefined) fail("usage: bun lint.ts <document> [--config <path>]");
if (configFlag !== -1 && configArg === undefined) fail("--config needs a path");

const documentPath = resolve(documentArg);
const configPath = resolve(
  configArg ?? `${dirname(fileURLToPath(import.meta.url))}/redocly.yaml`,
);

const documentFile = Bun.file(documentPath);
if (!(await documentFile.exists())) fail(`${documentArg}: no such file`);

const doc: unknown = await documentFile
  .text()
  .then((text): unknown => JSON.parse(text))
  .catch(() => fail(`${documentArg}: not valid JSON`));

const configDir = dirname(configPath);
const documentKey = relative(configDir, documentPath);
await Bun.write(
  `${configDir}/.redocly.lint-ignore.yaml`,
  renderIgnoreFile(documentKey, ignoreEntries(doc)),
);

const redocly = (...extra: string[]) =>
  Bun.spawn(
    [`${import.meta.dir}/node_modules/.bin/redocly`, "lint", documentPath, "--config", configPath, ...extra],
    { cwd: import.meta.dir, stdout: "pipe", stderr: "inherit" },
  );

const readable = redocly();
process.stdout.write(await new Response(readable.stdout).text());
await readable.exited;

const json = redocly("--format=json");
const output = await new Response(json.stdout).text();
await json.exited;

const jsonStart = output.indexOf("{");
if (jsonStart === -1) fail("redocly printed no JSON report");

const report: unknown = JSON.parse(output.slice(jsonStart));

const totals = isRecord(report) ? report.totals : undefined;
if (!isRecord(totals)) fail("redocly printed no totals");

const countOf = (key: string): number => {
  const value = totals[key];
  return typeof value === "number" ? value : 0;
};

if (countOf("errors") > 0 || countOf("warnings") > 0) {
  fail(`lint failed: ${countOf("errors")} errors, ${countOf("warnings")} warnings`);
}
