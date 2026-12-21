const RANK_VALUES: Record<string, number> = {
  "2": 2,
  "3": 3,
  "4": 4,
  "5": 5,
  "6": 6,
  "7": 7,
  "8": 8,
  "9": 9,
  T: 10,
  J: 11,
  Q: 12,
  K: 13,
  A: 14,
};

const SUITS = new Set(["c", "d", "h", "s"]);

interface Card {
  rank: number;
  suit: string;
}

function parseHand(cards: string[]): Card[] {
  if (!Array.isArray(cards) || cards.length !== 7) {
    throw new Error("invalid hand");
  }
  const seen = new Set<string>();
  const parsed: Card[] = [];
  for (const card of cards) {
    if (typeof card !== "string" || card.length !== 2) {
      throw new Error("invalid hand");
    }
    const rank = RANK_VALUES[card[0]];
    const suit = card[1];
    if (rank === undefined || !SUITS.has(suit)) {
      throw new Error("invalid hand");
    }
    if (seen.has(card)) {
      throw new Error("invalid hand");
    }
    seen.add(card);
    parsed.push({ rank, suit });
  }
  return parsed;
}

function compareRanks(a: number[], b: number[]): number {
  const length = Math.max(a.length, b.length);
  for (let i = 0; i < length; i += 1) {
    const x = a[i] ?? 0;
    const y = b[i] ?? 0;
    if (x !== y) return x > y ? 1 : -1;
  }
  return 0;
}

function evaluateFive(cards: Card[]): number[] {
  const ranks = cards.map((c) => c.rank).sort((a, b) => b - a);
  const counts = new Map<number, number>();
  for (const rank of ranks) {
    counts.set(rank, (counts.get(rank) ?? 0) + 1);
  }

  const flush = cards.every((card) => card.suit === cards[0].suit);
  const unique = [...counts.keys()].sort((a, b) => b - a);
  let straightHigh = 0;
  if (unique.length === 5) {
    if (unique[0] - unique[4] === 4) {
      straightHigh = unique[0];
    } else if (unique[0] === 14 && unique[1] === 5 && unique[4] === 2) {
      straightHigh = 5;
    }
  }

  const groups = [...counts.entries()]
    .map(([rank, count]) => ({ rank, count }))
    .sort((a, b) => b.count - a.count || b.rank - a.rank);

  if (flush && straightHigh > 0) {
    return [8, straightHigh];
  }
  if (groups[0].count === 4) {
    return [7, groups[0].rank, groups[1].rank];
  }
  if (groups[0].count === 3 && groups[1].count === 2) {
    return [6, groups[0].rank, groups[1].rank];
  }
  if (flush) {
    return [5, ...ranks];
  }
  if (straightHigh > 0) {
    return [4, straightHigh];
  }
  if (groups[0].count === 3) {
    const kickers = groups
      .filter((g) => g.count === 1)
      .map((g) => g.rank)
      .sort((a, b) => b - a);
    return [3, groups[0].rank, kickers[0], kickers[1]];
  }
  const pairs = groups
    .filter((g) => g.count === 2)
    .map((g) => g.rank)
    .sort((a, b) => b - a);
  if (pairs.length === 2) {
    const kicker = groups.find((g) => g.count === 1)?.rank ?? 0;
    return [2, pairs[0], pairs[1], kicker];
  }
  if (pairs.length === 1) {
    const kickers = groups
      .filter((g) => g.count === 1)
      .map((g) => g.rank)
      .sort((a, b) => b - a);
    return [1, pairs[0], kickers[0], kickers[1], kickers[2]];
  }
  return [0, ...ranks];
}

function bestHand(cards: Card[]): number[] {
  let best: number[] | null = null;
  for (let i = 0; i < cards.length; i += 1) {
    for (let j = i + 1; j < cards.length; j += 1) {
      for (let k = j + 1; k < cards.length; k += 1) {
        for (let l = k + 1; l < cards.length; l += 1) {
          for (let m = l + 1; m < cards.length; m += 1) {
            const value = evaluateFive([cards[i], cards[j], cards[k], cards[l], cards[m]]);
            if (best === null || compareRanks(value, best) > 0) {
              best = value;
            }
          }
        }
      }
    }
  }
  if (best === null) {
    throw new Error("invalid hand");
  }
  return best;
}

export function compareHands(a: string[], b: string[]): number {
  const handA = bestHand(parseHand(a));
  const handB = bestHand(parseHand(b));
  return compareRanks(handA, handB);
}
