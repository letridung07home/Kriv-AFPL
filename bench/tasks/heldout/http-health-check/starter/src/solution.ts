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

export async function checkEndpoints(_http: Http, _urls: string[]): Promise<ProbeResult[]> {
  return [];
}
