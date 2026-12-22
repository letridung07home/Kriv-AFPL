function parseVersion(version: string): bigint[] {
  const parts = version.split(".");
  if (parts.length !== 3) {
    throw new Error("invalid version");
  }
  const out: bigint[] = [];
  for (const part of parts) {
    if (!/^(0|[1-9][0-9]*)$/.test(part)) {
      throw new Error("invalid version");
    }
    out.push(BigInt(part));
  }
  return out;
}

export function compareVersions(a: string, b: string): number {
  const pa = parseVersion(a);
  const pb = parseVersion(b);
  for (let i = 0; i < 3; i += 1) {
    if (pa[i] < pb[i]) {
      return -1;
    }
    if (pa[i] > pb[i]) {
      return 1;
    }
  }
  return 0;
}
