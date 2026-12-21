export interface Rng {
  nextInt(maxExclusive: number): number;
}

export function seededShuffle(items: number[], rng: Rng): number[] {
  void rng;
  return [...items];
}
