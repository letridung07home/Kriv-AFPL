export interface UserInput {
  name: unknown;
  email: unknown;
  age: unknown;
}

function isValidName(value: unknown): boolean {
  if (typeof value !== "string") return false;
  const length = value.trim().length;
  return length >= 1 && length <= 50;
}

function isValidEmail(value: unknown): boolean {
  if (typeof value !== "string") return false;
  if (value.length < 3 || value.length > 254) return false;
  if (/\s/.test(value)) return false;
  const parts = value.split("@");
  if (parts.length !== 2) return false;
  const local = parts[0];
  const domain = parts[1];
  if (local.length === 0) return false;
  if (!domain.includes(".")) return false;
  for (const label of domain.split(".")) {
    if (label.length === 0) return false;
  }
  return true;
}

function isValidAge(value: unknown): boolean {
  return typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= 150;
}

export function validateUser(user: UserInput): string[] {
  const errors: string[] = [];
  if (!isValidName(user.name)) errors.push("name:invalid");
  if (!isValidEmail(user.email)) errors.push("email:invalid");
  if (!isValidAge(user.age)) errors.push("age:invalid");
  return errors;
}
