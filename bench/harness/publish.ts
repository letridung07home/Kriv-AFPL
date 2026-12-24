import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import {
  DEFAULT_RELEASE_REPO,
  DEFAULT_RELEASE_TAG,
  fullReportUrl,
  sha256Hex,
} from "./report.ts";

export type FetchLike = typeof fetch;

interface ReleaseAsset {
  id: number;
  name: string;
  digest?: string | null;
  browser_download_url: string;
}

interface Release {
  upload_url: string;
  assets: ReleaseAsset[];
}

export interface PublishFullOptions {
  files: string[];
  token: string;
  replace?: boolean;
  fetchImpl?: FetchLike;
}

export interface PublishedFullFile {
  asset: string;
  url: string;
  status: "uploaded" | "replaced" | "skipped";
}

const API_ROOT = `https://api.github.com/repos/${DEFAULT_RELEASE_REPO}`;

export function githubToken(env: NodeJS.ProcessEnv = process.env): string | undefined {
  return env.GITHUB_TOKEN?.trim() || env.GH_TOKEN?.trim();
}

function headers(token: string, extra: Record<string, string> = {}): Record<string, string> {
  return {
    Authorization: `Bearer ${token}`,
    Accept: "application/vnd.github+json",
    "X-GitHub-Api-Version": "2022-11-28",
    "User-Agent": "kriv-bench",
    ...extra,
  };
}

async function errorText(res: Response): Promise<string> {
  const text = await res.text().catch(() => "");
  return `${res.status} ${res.statusText}${text ? `: ${text.slice(0, 300)}` : ""}`;
}

async function findOrCreateRelease(fetchImpl: FetchLike, token: string): Promise<Release> {
  const existing = await fetchImpl(
    `${API_ROOT}/releases/tags/${encodeURIComponent(DEFAULT_RELEASE_TAG)}`,
    { headers: headers(token) },
  );
  if (existing.ok) return (await existing.json()) as Release;
  if (existing.status !== 404) {
    throw new Error(`Cannot read release ${DEFAULT_RELEASE_TAG}: ${await errorText(existing)}`);
  }
  const created = await fetchImpl(`${API_ROOT}/releases`, {
    method: "POST",
    headers: headers(token, { "Content-Type": "application/json" }),
    body: JSON.stringify({
      tag_name: DEFAULT_RELEASE_TAG,
      name: "Benchmark full reports",
      body: "Full benchmark report JSON files. The small summary JSON files are in git under bench/results/.",
      draft: false,
      prerelease: false,
    }),
  });
  if (!created.ok) {
    throw new Error(`Cannot create release ${DEFAULT_RELEASE_TAG}: ${await errorText(created)}`);
  }
  return (await created.json()) as Release;
}

export async function publishFullFiles(
  options: PublishFullOptions,
): Promise<PublishedFullFile[]> {
  const fetchImpl = options.fetchImpl ?? fetch;
  if (options.files.length === 0) {
    throw new Error("publish-full needs at least one report.full.json path");
  }
  const files = options.files.map((file) => path.resolve(file));
  for (const file of files) {
    if (!file.endsWith(".full.json")) {
      throw new Error(`Not a full report file (expected *.full.json): ${file}`);
    }
    if (!existsSync(file)) {
      throw new Error(`Full report file not found: ${file}`);
    }
  }
  const release = await findOrCreateRelease(fetchImpl, options.token);
  release.assets ??= [];
  const uploadBase = release.upload_url.replace(/\{\?[^}]*\}$/, "");
  const published: PublishedFullFile[] = [];

  for (const file of files) {
    const bytes = readFileSync(file);
    const digest = `sha256:${sha256Hex(bytes)}`;
    const assetName = path.basename(file);
    const existing = release.assets.find((asset) => asset.name === assetName);
    if (existing) {
      if (existing.digest === digest) {
        published.push({ asset: assetName, url: fullReportUrl(assetName), status: "skipped" });
        continue;
      }
      if (!options.replace) {
        throw new Error(
          `Release asset ${assetName} exists with a different digest; pass --replace to overwrite it`,
        );
      }
      const removed = await fetchImpl(`${API_ROOT}/releases/assets/${existing.id}`, {
        method: "DELETE",
        headers: headers(options.token),
      });
      if (!removed.ok && removed.status !== 404) {
        throw new Error(`Cannot remove old asset ${assetName}: ${await errorText(removed)}`);
      }
    }
    const upload = await fetchImpl(
      `${uploadBase}?name=${encodeURIComponent(assetName)}`,
      {
        method: "POST",
        headers: headers(options.token, { "Content-Type": "application/octet-stream" }),
        body: bytes,
      },
    );
    if (!upload.ok) {
      throw new Error(`Cannot upload ${assetName}: ${await errorText(upload)}`);
    }
    const asset = (await upload.json()) as ReleaseAsset;
    release.assets = release.assets.filter((entry) => entry.name !== assetName).concat(asset);
    published.push({
      asset: assetName,
      url: asset.browser_download_url || fullReportUrl(assetName),
      status: existing ? "replaced" : "uploaded",
    });
  }
  return published;
}
