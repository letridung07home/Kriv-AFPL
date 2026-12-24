import { createHash } from "node:crypto";
import path from "node:path";
import type { BenchSummary, FullReportRef, ReportSummary } from "./metrics.ts";

// Full report JSON files live outside git as assets of this GitHub release.
// The small summary JSON in git holds the URL, byte size, and SHA-256.
export const DEFAULT_RELEASE_REPO = "letridung07home/Kriv-AFPL";
export const DEFAULT_RELEASE_TAG = "bench-runs";

export function fullReportUrl(
  assetName: string,
  repo = DEFAULT_RELEASE_REPO,
  tag = DEFAULT_RELEASE_TAG,
): string {
  return `https://github.com/${repo}/releases/download/${encodeURIComponent(tag)}/${encodeURIComponent(assetName)}`;
}

export function sha256Hex(data: string | Uint8Array): string {
  return createHash("sha256").update(data).digest("hex");
}

export function buildReportFiles(full: BenchSummary, outPrefix: string) {
  const fullJson = JSON.stringify(full, null, 2) + "\n";
  const fullReport: FullReportRef = {
    url: fullReportUrl(`${path.basename(outPrefix)}.full.json`),
    bytes: Buffer.byteLength(fullJson, "utf8"),
    sha256: sha256Hex(fullJson),
  };
  const summary: ReportSummary = { meta: full.meta, metrics: full.metrics, fullReport };
  return {
    fullJson,
    summary,
    summaryJson: JSON.stringify(summary, null, 2) + "\n",
  };
}
