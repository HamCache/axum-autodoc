const baseUrl = process.env.API_URL ?? "http://localhost:3000";

const download = async (path: string, target: string): Promise<void> => {
  const response = await fetch(`${baseUrl}${path}`);
  if (!response.ok) throw new Error(`GET ${path} returned ${response.status}`);
  await Bun.write(target, await response.text());
};

await download("/client.ts", "api.ts");
await download("/openapi/json", "openapi.json");
