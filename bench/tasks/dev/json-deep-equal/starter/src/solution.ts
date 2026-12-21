export type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export function jsonDeepEqual(a: JsonValue, b: JsonValue): boolean {
  return false;
}
