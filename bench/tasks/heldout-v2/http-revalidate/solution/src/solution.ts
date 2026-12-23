export interface HttpRequest {
  method: string;
  url: string;
  headers: Record<string, string>;
  body: string | null;
}

export interface HttpResponse {
  status: number;
  body: string;
}

export interface Http {
  request(req: HttpRequest): Promise<HttpResponse>;
}

export interface ResourceResult {
  changed: boolean;
  etag: string;
  payload: string;
}

function parseResource(body: string): { etag: string; payload: string } {
  let parsed: unknown;
  try {
    parsed = JSON.parse(body);
  } catch {
    throw new Error("invalid response");
  }
  if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new Error("invalid response");
  }
  const record = parsed as Record<string, unknown>;
  const etag = record.etag;
  const payload = record.payload;
  if (typeof etag !== "string" || etag.length === 0) {
    throw new Error("invalid response");
  }
  if (typeof payload !== "string") {
    throw new Error("invalid response");
  }
  return { etag, payload };
}

export async function revalidateResource(
  http: Http,
  url: string,
  cachedEtag: string | null,
): Promise<ResourceResult> {
  const headers: Record<string, string> = { accept: "application/json" };
  if (cachedEtag !== null) {
    headers["if-none-match"] = cachedEtag;
  }
  const response = await http.request({
    method: "GET",
    url,
    headers,
    body: null,
  });
  if (response.status === 304) {
    if (cachedEtag === null) {
      throw new Error("unexpected 304");
    }
    return { changed: false, etag: cachedEtag, payload: "" };
  }
  if (response.status === 404) {
    throw new Error("not found");
  }
  if (response.status !== 200) {
    throw new Error("unexpected status: " + response.status);
  }
  const resource = parseResource(response.body);
  return { changed: true, etag: resource.etag, payload: resource.payload };
}
