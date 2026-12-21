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
  void http;
  void lines;
  return { ok: false, errors: ["not implemented"] };
}
