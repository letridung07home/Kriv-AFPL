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
  void queue;
  void name;
  void delayMs;
  void clock;
}

export function popDue(queue: DeadlineQueue, clock: Clock): string[] {
  void queue;
  void clock;
  return [];
}
