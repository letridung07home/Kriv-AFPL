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

export interface ProbeResult {
  url: string;
  ok: boolean;
  status: number;
}

export async function checkEndpoints(http: Http, urls: string[]): Promise<ProbeResult[]> {
  const results: ProbeResult[] = [];
  for (const url of urls) {
    const response = await http.request({
      method: "GET",
      url,
      headers: { accept: "text/plain" },
      body: null,
    });
    results.push({
      url,
      ok: response.status >= 200 && response.status < 300,
      status: response.status,
    });
  }
  return results;
}
