export function mergeIntervals(intervals: [number, number][]): [number, number][] {
  const sorted: [number, number][] = [];
  for (const interval of intervals) {
    if (interval[0] > interval[1]) throw new Error("invalid interval");
    sorted.push([interval[0], interval[1]]);
  }
  sorted.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const merged: [number, number][] = [];
  for (const [start, end] of sorted) {
    const last = merged[merged.length - 1];
    if (last && start <= last[1]) {
      if (end > last[1]) last[1] = end;
    } else {
      merged.push([start, end]);
    }
  }
  return merged;
}
