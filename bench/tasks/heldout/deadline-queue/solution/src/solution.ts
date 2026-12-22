export interface Clock {
  nowMs(): number;
}
export interface QueueItem {
  name: string;
  dueMs: number;
}
export interface DeadlineQueue {
  items: QueueItem[];
}

export function addDeadline(
  queue: DeadlineQueue,
  name: string,
  delayMs: number,
  clock: Clock,
): void {
  if (!Number.isInteger(delayMs) || delayMs < 0) {
    throw new Error("invalid delay");
  }
  queue.items.push({ name, dueMs: clock.nowMs() + delayMs });
}

export function popDue(queue: DeadlineQueue, clock: Clock): string[] {
  const now = clock.nowMs();
  const due: QueueItem[] = [];
  const remaining: QueueItem[] = [];
  for (const item of queue.items) {
    if (item.dueMs <= now) {
      due.push(item);
    } else {
      remaining.push(item);
    }
  }
  due.sort((a, b) => {
    if (a.dueMs !== b.dueMs) return a.dueMs - b.dueMs;
    if (a.name < b.name) return -1;
    if (a.name > b.name) return 1;
    return 0;
  });
  queue.items.splice(0, queue.items.length, ...remaining);
  return due.map((item) => item.name);
}
