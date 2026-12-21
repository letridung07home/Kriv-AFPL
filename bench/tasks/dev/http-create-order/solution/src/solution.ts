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
export interface OrderLine {
  sku: string;
  qty: number;
}
export type CreateOrderResult =
  | { ok: true; orderId: string }
  | { ok: false; errors: string[] };

export async function createOrder(http: Http, lines: OrderLine[]): Promise<CreateOrderResult> {
  const response = await http.request({
    method: "POST",
    url: "https://api.example.test/orders",
    headers: { "content-type": "application/json", accept: "application/json" },
    body: JSON.stringify({ lines }),
  });
  if (response.status === 201) {
    let parsed: unknown;
    try {
      parsed = JSON.parse(response.body);
    } catch {
      throw new Error("invalid order response");
    }
    if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
      throw new Error("invalid order response");
    }
    const obj = parsed as Record<string, unknown>;
    if (typeof obj.orderId !== "string") {
      throw new Error("invalid order response");
    }
    return { ok: true, orderId: obj.orderId };
  }
  if (response.status === 422) {
    let parsed: unknown;
    try {
      parsed = JSON.parse(response.body);
    } catch {
      throw new Error("invalid error response");
    }
    if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
      throw new Error("invalid error response");
    }
    const obj = parsed as Record<string, unknown>;
    if (!Array.isArray(obj.errors) || !obj.errors.every((item) => typeof item === "string")) {
      throw new Error("invalid error response");
    }
    const errors: string[] = [];
    for (const item of obj.errors) {
      errors.push(item as string);
    }
    return { ok: false, errors };
  }
  throw new Error(`http ${response.status}`);
}
