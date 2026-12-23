export interface Job {
  id: string;
  duration: number;
  deps: string[];
}

export interface CriticalPath {
  duration: number;
  path: string[];
}

function comparePaths(a: string[], b: string[]): number {
  const n = Math.min(a.length, b.length);
  for (let i = 0; i < n; i += 1) {
    if (a[i] < b[i]) return -1;
    if (a[i] > b[i]) return 1;
  }
  return a.length - b.length;
}

function isBetter(duration: number, path: string[], bestDuration: number, bestPath: string[]): boolean {
  if (duration !== bestDuration) return duration > bestDuration;
  return comparePaths(path, bestPath) < 0;
}

export function criticalPath(jobs: Job[]): CriticalPath {
  const byId = new Map<string, Job>();
  for (const job of jobs) {
    if (job.id.length === 0) throw new Error("invalid id");
    if (!Number.isInteger(job.duration) || job.duration < 0) throw new Error("invalid duration");
    if (byId.has(job.id)) throw new Error("duplicate id");
    byId.set(job.id, job);
  }
  for (const job of jobs) {
    const seen = new Set<string>();
    for (const dep of job.deps) {
      if (!byId.has(dep)) throw new Error(`unknown dependency: ${dep}`);
      if (seen.has(dep)) throw new Error(`duplicate dependency: ${dep}`);
      seen.add(dep);
    }
  }
  if (jobs.length === 0) return { duration: 0, path: [] };
  const dependents = new Map<string, string[]>();
  const indegree = new Map<string, number>();
  for (const job of jobs) {
    dependents.set(job.id, []);
    indegree.set(job.id, job.deps.length);
  }
  for (const job of jobs) {
    for (const dep of job.deps) {
      (dependents.get(dep) as string[]).push(job.id);
    }
  }
  const bestDur = new Map<string, number>();
  const bestPath = new Map<string, string[]>();
  const queue: string[] = [];
  for (const job of jobs) {
    if (indegree.get(job.id) === 0) {
      bestDur.set(job.id, job.duration);
      bestPath.set(job.id, [job.id]);
      queue.push(job.id);
    }
  }
  let processed = 0;
  while (queue.length > 0) {
    const id = queue.shift() as string;
    processed += 1;
    for (const nextId of dependents.get(id) as string[]) {
      const job = byId.get(nextId) as Job;
      const candidateDur = (bestDur.get(id) as number) + job.duration;
      const candidatePath = [...(bestPath.get(id) as string[]), nextId];
      const currentDur = bestDur.get(nextId);
      const currentPath = bestPath.get(nextId);
      if (
        currentDur === undefined ||
        currentPath === undefined ||
        isBetter(candidateDur, candidatePath, currentDur, currentPath)
      ) {
        bestDur.set(nextId, candidateDur);
        bestPath.set(nextId, candidatePath);
      }
      const remaining = (indegree.get(nextId) as number) - 1;
      indegree.set(nextId, remaining);
      if (remaining === 0) queue.push(nextId);
    }
  }
  if (processed !== jobs.length) throw new Error("cycle");
  let resultDur = 0;
  let resultPath: string[] = [];
  for (const job of jobs) {
    const duration = bestDur.get(job.id) as number;
    const path = bestPath.get(job.id) as string[];
    if (resultPath.length === 0 || isBetter(duration, path, resultDur, resultPath)) {
      resultDur = duration;
      resultPath = path;
    }
  }
  return { duration: resultDur, path: resultPath };
}
