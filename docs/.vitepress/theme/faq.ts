export interface FaqItem {
  q: string;
  a: string;
}

export const isFaqItem = (value: unknown): value is FaqItem =>
  typeof value === "object" &&
  value !== null &&
  "q" in value &&
  typeof value.q === "string" &&
  "a" in value &&
  typeof value.a === "string";
