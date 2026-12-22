# Deadline queue

Implement these types and functions:

```kriv
type QueueItem = { name: String, due_ms: Int }

type DeadlineQueue = { items: [QueueItem] }

fn add_deadline(queue: DeadlineQueue, name: String, delay_ms: Int) needs { time }
fn pop_due(queue: DeadlineQueue) -> [String] needs { time }
```

Rules:
- `add_deadline` computes `due_ms = time.now_ms() + delay_ms` and appends `QueueItem { name: name, due_ms: due_ms }` to `queue.items`.
- `delay_ms` must be a non-negative integer. A negative value fails with `"invalid delay"` and leaves the queue unchanged.
- `pop_due` removes every item in `queue.items` with `due_ms <= time.now_ms()` (inclusive).
- `pop_due` returns the names of the removed items ordered by `due_ms` ascending; items with equal `due_ms` are ordered by `name` ascending (scalar order).
- Items that are not due stay in `queue.items` in their original relative order.
- When no items are due, `pop_due` returns `[]` and does not change `queue.items`.
- Read time only through `time.now_ms()`.
- `queue` is a shared mutable struct: changes to `queue.items` are visible to the caller.

Example:
- At `now = 1000`, `add_deadline(queue, "a", 500)` adds `{ name: "a", due_ms: 1500 }`.
- At `now = 1499`, `pop_due(queue)` returns `[]`.
- At `now = 1500`, `pop_due(queue)` returns `["a"]` and removes the item.

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: `add_deadline` and `pop_due` declare `needs { time }` and read `time.now_ms()`. Tests set the time with `fake.clock(ms)` and call the functions without a clock argument.
- Kriv `Int` has no non-integer values; the test case for a non-integer delay is omitted. The `dueMs` and `delayMs` fields/parameters are named `due_ms` and `delay_ms`.
