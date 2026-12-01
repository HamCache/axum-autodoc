type Operation = { path: string; method: string; pointer: string; value: Record<string, unknown> };

const methods = ["get", "put", "post", "delete", "options", "head", "patch", "trace", "query"];

export const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const escapeToken = (token: string): string => token.replaceAll("~", "~0").replaceAll("/", "~1");

const operationsOf = (doc: Record<string, unknown>): Operation[] => {
  if (!isRecord(doc.paths)) return [];
  return Object.entries(doc.paths).flatMap(([path, item]) => {
    if (!isRecord(item)) return [];
    return methods.flatMap((method) => {
      const value = item[method];
      return isRecord(value)
        ? [{ path, method, pointer: `#/paths/${escapeToken(path)}/${method}`, value }]
        : [];
    });
  });
};

const cookieStylePointers = (doc: Record<string, unknown>): string[] => {
  if (typeof doc.openapi !== "string" || !doc.openapi.startsWith("3.2")) return [];
  return operationsOf(doc).flatMap(({ pointer, value }) => {
    if (!Array.isArray(value.parameters)) return [];
    return value.parameters.flatMap((parameter: unknown, index) =>
      isRecord(parameter) && parameter.in === "cookie" && parameter.style === "cookie"
        ? [`${pointer}/parameters/${index}/style`]
        : [],
    );
  });
};

const websocketPointers = (doc: Record<string, unknown>): string[] =>
  operationsOf(doc).flatMap(({ pointer, value }) =>
    "x-autodoc-websocket" in value ? [`${pointer}/responses`] : [],
  );

const hasParameters = (doc: Record<string, unknown>, operation: Operation): boolean => {
  const pathItem = isRecord(doc.paths) ? doc.paths[operation.path] : undefined;
  const own = operation.value.parameters;
  const shared = isRecord(pathItem) ? pathItem.parameters : undefined;
  return (Array.isArray(own) && own.length > 0) || (Array.isArray(shared) && shared.length > 0);
};

const hasClientErrorResponse = (operation: Operation): boolean =>
  isRecord(operation.value.responses) &&
  Object.keys(operation.value.responses).some((status) => status.startsWith("4"));

const unrejectablePointers = (doc: Record<string, unknown>): string[] =>
  operationsOf(doc).flatMap((operation) =>
    hasParameters(doc, operation) ||
    operation.value.requestBody !== undefined ||
    hasClientErrorResponse(operation)
      ? []
      : [`${operation.pointer}/responses`],
  );

type RefSets = { fromExtensions: Set<string>; fromElsewhere: Set<string> };

const collectRefs = (node: unknown, inExtension: boolean, refs: RefSets): void => {
  if (Array.isArray(node)) {
    for (const item of node) collectRefs(item, inExtension, refs);
    return;
  }
  if (!isRecord(node)) return;
  for (const [key, value] of Object.entries(node)) {
    if (key === "$ref" && typeof value === "string") {
      (inExtension ? refs.fromExtensions : refs.fromElsewhere).add(value);
    } else {
      collectRefs(value, inExtension || key.startsWith("x-autodoc-"), refs);
    }
  }
};

const extensionOnlyComponentPointers = (doc: Record<string, unknown>): string[] => {
  const refs: RefSets = { fromExtensions: new Set(), fromElsewhere: new Set() };
  collectRefs(doc, false, refs);
  return [...refs.fromExtensions].filter(
    (ref) => ref.startsWith("#/components/") && !refs.fromElsewhere.has(ref),
  );
};

const nonEmpty = (entries: Record<string, string[]>): Record<string, string[]> =>
  Object.fromEntries(Object.entries(entries).filter(([, pointers]) => pointers.length > 0));

export const ignoreEntries = (doc: unknown): Record<string, string[]> => {
  if (!isRecord(doc)) return {};
  return nonEmpty({
    struct: cookieStylePointers(doc),
    "operation-2xx-response": websocketPointers(doc),
    "operation-4xx-response": unrejectablePointers(doc),
    "no-unused-components": extensionOnlyComponentPointers(doc),
  });
};

export const renderIgnoreFile = (documentKey: string, entries: Record<string, string[]>): string => {
  if (Object.keys(entries).length === 0) return "{}\n";
  const rules = Object.entries(entries).map(
    ([rule, pointers]) =>
      `  ${JSON.stringify(rule)}:\n${pointers.map((pointer) => `    - ${JSON.stringify(pointer)}\n`).join("")}`,
  );
  return `${JSON.stringify(documentKey)}:\n${rules.join("")}`;
};
