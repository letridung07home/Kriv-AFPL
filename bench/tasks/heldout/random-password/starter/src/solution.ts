export interface Rng {
  nextInt(maxExclusive: number): number;
}

export function generatePassword(_length: number, _rng: Rng): string {
  return "";
}
