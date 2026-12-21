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
  void service;
  void clock;
  void maxAttempts;
  throw new Error("attempts exhausted");
}
