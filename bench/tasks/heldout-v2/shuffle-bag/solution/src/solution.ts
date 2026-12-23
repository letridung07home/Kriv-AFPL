export interface Rng {
  nextInt(maxExclusive: number): number;
}

const PIECES = ["I", "J", "L", "O", "S", "T", "Z"];

function shuffledBag(rng: Rng): string[] {
  const bag = [...PIECES];
  for (let i = 6; i >= 1; i -= 1) {
    const j = rng.nextInt(i + 1);
    const tmp = bag[i];
    bag[i] = bag[j];
    bag[j] = tmp;
  }
  return bag;
}

export function nextPieces(rng: Rng, count: number): string[] {
  if (count < 0) {
    throw new Error("invalid count");
  }
  const out: string[] = [];
  let bag: string[] = [];
  let nextIndex = 0;
  for (let k = 0; k < count; k += 1) {
    if (nextIndex >= bag.length) {
      bag = shuffledBag(rng);
      nextIndex = 0;
    }
    out.push(bag[nextIndex]);
    nextIndex += 1;
  }
  return out;
}
