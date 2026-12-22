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

interface Page {
  items: Item[];
  next: string | null;
}

function parsePage(body: string): Page {
  let parsed: unknown;
  try {
    parsed = JSON.parse(body);
  } catch {
    throw new Error("invalid page");
  }
  if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) {
    throw new Error("invalid page");
  }
  const obj = parsed as Record<string, unknown>;
  const rawItems = obj.items;
  const rawNext = obj.next;
  if (!Array.isArray(rawItems)) {
    throw new Error("invalid page");
  }
  if (rawNext !== null && (typeof rawNext !== "string" || rawNext.length === 0)) {
    throw new Error("invalid page");
  }
  const items: Item[] = [];
  for (const raw of rawItems) {
    if (typeof raw !== "object" || raw === null || Array.isArray(raw)) {
      throw new Error("invalid page");
    }
    const rec = raw as Record<string, unknown>;
    if (typeof rec.id !== "string" || typeof rec.name !== "string") {
      throw new Error("invalid page");
    }
    items.push({ id: rec.id, name: rec.name });
  }
  return { items, next: rawNext as string | null };
}

export async function fetchAllItems(http: Http, startUrl: string): Promise<Item[]> {
  const all: Item[] = [];
  let url: string | null = startUrl;
  let pages = 0;
  while (url !== null) {
    if (pages >= 100) {
      throw new Error("too many pages");
    }
    pages += 1;
    const response = await http.request({
      method: "GET",
      url,
      headers: { accept: "application/json" },
      body: null,
    });
    if (response.status !== 200) {
      throw new Error("http " + response.status);
    }
    const page = parsePage(response.body);
    for (const item of page.items) {
      all.push(item);
    }
    url = page.next;
  }
  return all;
}
