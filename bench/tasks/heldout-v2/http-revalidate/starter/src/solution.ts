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

export async function revalidateResource(
  _http: Http,
  _url: string,
  _cachedEtag: string | null,
): Promise<ResourceResult> {
  void _http;
  void _url;
  void _cachedEtag;
  return { changed: false, etag: "", payload: "" };
}
