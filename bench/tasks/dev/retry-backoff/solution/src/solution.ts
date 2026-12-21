export interface AttemptService {
  attempt(n: number): Promise<string>;
}
export interface Clock {
  sleep(ms: number): Promise<void>;
}

export async function fetchWithRetry(
  service: AttemptService,
  clock: Clock,
  maxAttempts: number,
): Promise<string> {
  if (maxAttempts < 1) {
    throw new Error("invalid maxAttempts");
  }
  for (let n = 1; n <= maxAttempts; n += 1) {
    let value = "";
    try {
      value = await service.attempt(n);
    } catch {
      value = "";
    }
    if (value !== "") {
      return value;
    }
    if (n < maxAttempts) {
      const delay = 100 * Math.pow(2, n - 1);
      await clock.sleep(delay);
    }
  }
  throw new Error("attempts exhausted");
}
