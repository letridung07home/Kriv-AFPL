export interface Rng {
  nextInt(maxExclusive: number): number;
}

const CLASSES = [
  "abcdefghijklmnopqrstuvwxyz",
  "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
  "0123456789",
  "!@#$%^&*-_=+",
];

export function generatePassword(length: number, rng: Rng): string {
  if (!Number.isInteger(length) || length < 1 || length > 64) {
    throw new Error("invalid length");
  }
  let password = "";
  for (let n = 0; n < length; n += 1) {
    const cls = rng.nextInt(4);
    const pool = CLASSES[cls];
    const index = rng.nextInt(pool.length);
    password += pool[index];
  }
  return password;
}
