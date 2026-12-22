# Deadline queue

Implement these functions and types:

```ts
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
export function addDeadline(queue: DeadlineQueue, name: string, delayMs: number, clock: Clock): void;
export function popDue(queue: DeadlineQueue, clock: Clock): string[];
```

Rules:
- `addDeadline` computes `dueMs = clock.nowMs() + delayMs` and appends `{ name, dueMs }` to `queue.items`.
- `delayMs` must be a non-negative integer. Any other value throws `new Error("invalid delay")` and leaves the queue unchanged.
- `popDue` removes every item in `queue.items` with `dueMs <= clock.nowMs()` (inclusive).
- `popDue` returns the names of the removed items ordered by `dueMs` ascending; items with equal `dueMs` are ordered by `name` ascending (scalar order).
- Items that are not due stay in `queue.items` in their original relative order.
- When no items are due, `popDue` returns `[]` and does not change `queue.items`.
- Read time only from the `Clock` argument.

Example:
- At `now = 1000`, `addDeadline(queue, "a", 500, clock)` adds `{ name: "a", dueMs: 1500 }`.
- At `now = 1499`, `popDue(queue, clock)` returns `[]`.
- At `now = 1500`, `popDue(queue, clock)` returns `["a"]` and removes the item.
