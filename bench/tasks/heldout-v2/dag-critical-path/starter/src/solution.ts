export interface Job {
  id: string;
  duration: number;
  deps: string[];
}

export interface CriticalPath {
  duration: number;
  path: string[];
}

export function criticalPath(jobs: Job[]): CriticalPath {
  void jobs;
  return { duration: 0, path: [] };
}
