const baseUrl = process.env.API_URL ?? "http://localhost:3000";

const download = async (path: string, target: string): Promise<void> => {
  const response = await fetch(`${baseUrl}${path}`);
  if (!response.ok) throw new Error(`GET ${path} returned ${response.status}`);
  await Bun.write(target, await response.text());
};

await download("/client.ts", "api.ts");
await download("/openapi/json", "openapi.json");

const expectedVersion = process.env.OPENAPI_VERSION;
if (expectedVersion !== undefined) {
  const served: unknown = JSON.parse(await Bun.file("openapi.json").text());
  const version =
    typeof served === "object" && served !== null && "openapi" in served ? served.openapi : undefined;
  if (version !== expectedVersion) {
    throw new Error(`served openapi ${String(version)}, expected ${expectedVersion}`);
  }
}
