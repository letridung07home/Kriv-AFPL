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

export interface Item {
  id: string;
  name: string;
}

export async function fetchAllItems(_http: Http, _startUrl: string): Promise<Item[]> {
  return [];
}
