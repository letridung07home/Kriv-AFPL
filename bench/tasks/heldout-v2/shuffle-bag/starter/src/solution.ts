export interface Rng {
  nextInt(maxExclusive: number): number;
}

export function nextPieces(rng: Rng, count: number): string[] {
  void rng;
  void count;
  return [];
}
