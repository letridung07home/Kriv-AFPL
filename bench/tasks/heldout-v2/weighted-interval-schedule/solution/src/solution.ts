export interface Interval {
  id: string;
  start: number;
  end: number;
  weight: number;
}

interface Candidate {
  weight: number;
  ids: string[];
}

function compareIds(a: string[], b: string[]): number {
  const n = Math.min(a.length, b.length);
  for (let i = 0; i < n; i += 1) {
    if (a[i] < b[i]) return -1;
    if (a[i] > b[i]) return 1;
  }
  return a.length - b.length;
}

function isBetter(a: Candidate, b: Candidate): boolean {
  if (a.weight !== b.weight) return a.weight > b.weight;
  if (a.ids.length !== b.ids.length) return a.ids.length < b.ids.length;
  return compareIds(a.ids, b.ids) < 0;
}

export function scheduleIntervals(intervals: Interval[]): string[] {
  const seen = new Set<string>();
  for (const interval of intervals) {
    if (
      interval.id.length === 0 ||
      !Number.isInteger(interval.start) ||
      !Number.isInteger(interval.end) ||
      !Number.isInteger(interval.weight) ||
      interval.end <= interval.start ||
      interval.weight <= 0
    ) {
      throw new Error("invalid interval");
    }
    if (seen.has(interval.id)) {
      throw new Error("duplicate id");
    }
    seen.add(interval.id);
  }
  if (intervals.length === 0) return [];
  const order = intervals.map((_, index) => index);
  order.sort((i, j) => {
    const a = intervals[i];
    const b = intervals[j];
    if (a.end !== b.end) return a.end - b.end;
    if (a.start !== b.start) return a.start - b.start;
    if (a.id < b.id) return -1;
    if (a.id > b.id) return 1;
    return 0;
  });
  const sorted = order.map((index) => intervals[index]);
  const dp: Candidate[] = [{ weight: 0, ids: [] }];
  for (let i = 1; i <= sorted.length; i += 1) {
    const current = sorted[i - 1];
    let best = dp[i - 1];
    let compatible = 0;
    for (let j = i - 1; j >= 1; j -= 1) {
      if (sorted[j - 1].end <= current.start) {
        compatible = j;
        break;
      }
    }
    const previous = dp[compatible];
    const take: Candidate = {
      weight: previous.weight + current.weight,
      ids: [...previous.ids, current.id].sort(),
    };
    if (isBetter(take, best)) {
      best = take;
    }
    dp.push(best);
  }
  return dp[sorted.length].ids;
}
