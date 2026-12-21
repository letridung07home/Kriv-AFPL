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
export interface User {
  id: string;
  name: string;
  email: string;
}

export async function fetchUser(http: Http, id: string): Promise<User | null> {
  void http;
  void id;
  return null;
}
