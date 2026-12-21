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
  const response = await http.request({
    method: "GET",
    url: `https://api.example.test/users/${id}`,
    headers: { accept: "application/json" },
    body: null,
  });
  if (response.status === 404) {
    return null;
  }
  if (response.status !== 200) {
    throw new Error(`http ${response.status}`);
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(response.body);
  } catch {
    throw new Error("invalid user response");
  }
  if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new Error("invalid user response");
  }
  const obj = parsed as Record<string, unknown>;
  if (
    typeof obj.id !== "string" ||
    typeof obj.name !== "string" ||
    typeof obj.email !== "string"
  ) {
    throw new Error("invalid user response");
  }
  return { id: obj.id, name: obj.name, email: obj.email };
}
