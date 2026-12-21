export interface Rng {
  nextInt(maxExclusive: number): number;
}

export function seededShuffle(items: number[], rng: Rng): number[] {
  const out = items.slice();
  for (let i = out.length - 1; i >= 1; i -= 1) {
    const j = rng.nextInt(i + 1);
    const tmp = out[i];
    out[i] = out[j];
    out[j] = tmp;
  }
  return out;
}
