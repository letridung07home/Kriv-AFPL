export interface LedgerEvent {
  type: string;
  account: string;
  to?: string;
  amountCents: number;
  idempotencyKey?: string;
}

export type LedgerResult =
  | { ok: true; balances: Record<string, number>; applied: number; skippedDuplicates: number }
  | { ok: false; error: string; appliedSoFar: number };

export function runLedger(events: LedgerEvent[]): LedgerResult {
  const balances: Record<string, number> = {};
  const usedKeys = new Set<string>();
  let applied = 0;
  let skippedDuplicates = 0;

  const fail = (error: string): LedgerResult => ({ ok: false, error, appliedSoFar: applied });

  for (const event of events) {
    const type = event.type;
    const validType =
      type === "deposit" || type === "withdraw" || type === "transfer" || type === "fee";
    if (!validType) return fail("invalid event");
    if (typeof event.account !== "string" || event.account.length === 0) {
      return fail("invalid event");
    }
    if (type === "transfer") {
      if (
        typeof event.to !== "string" ||
        event.to.length === 0 ||
        event.to === event.account
      ) {
        return fail("invalid event");
      }
    }

    const amount = event.amountCents;
    if (
      typeof amount !== "number" ||
      !Number.isFinite(amount) ||
      !Number.isInteger(amount) ||
      amount <= 0
    ) {
      return fail("invalid amount");
    }

    const key = event.idempotencyKey;
    const hasKey = typeof key === "string" && key.length > 0;
    if (hasKey && usedKeys.has(key)) {
      skippedDuplicates += 1;
      continue;
    }

    const account = event.account;
    const current = Object.prototype.hasOwnProperty.call(balances, account)
      ? balances[account]
      : 0;
    if (type === "deposit") {
      balances[account] = current + amount;
    } else if (type === "withdraw" || type === "fee") {
      if (current < amount) return fail("insufficient funds");
      balances[account] = current - amount;
    } else {
      const target = event.to as string;
      if (current < amount) return fail("insufficient funds");
      const targetCurrent = Object.prototype.hasOwnProperty.call(balances, target)
        ? balances[target]
        : 0;
      balances[account] = current - amount;
      balances[target] = targetCurrent + amount;
    }

    if (hasKey) usedKeys.add(key);
    applied += 1;
  }

  return { ok: true, balances, applied, skippedDuplicates };
}
