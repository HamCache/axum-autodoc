export const reviveOwnObject =
  (fields: Record<string, Reviver>): Reviver =>
  (value) => {
    if (!isRecord(value)) return value;
    for (const [key, revive] of Object.entries(fields)) {
      if (Object.prototype.hasOwnProperty.call(value, key)) value[key] = revive(value[key]);
    }
    return value;
  };

export const reviveOwnVariants =
  (variants: Variant[], shared: Reviver | undefined, others: Reviver | undefined): Reviver =>
  (value) => {
    if (!isRecord(value)) return others === undefined ? value : others(value);
    const matches = variants.filter(
      (variant) =>
        variant.keys.every((key) => Object.prototype.hasOwnProperty.call(value, key)) &&
        Object.entries(variant.consts).every(([key, expected]) => value[key] === expected),
    );
    const [only, ...rest] = matches;
    const revive = only !== undefined && rest.length === 0 ? only.revive : shared;
    return revive === undefined ? value : revive(value);
  };
