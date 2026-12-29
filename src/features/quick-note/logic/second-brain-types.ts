export interface RetainRequest {
  bankId: string;
  content: string;
  context: string;
}

export interface SecondBrainConfig {
  apiUrl: string;
  token: string;
}

export interface HttpResponseLike {
  ok: boolean;
  status: number;
  json: () => Promise<unknown>;
}

export type FetchLike = (
  url: string,
  init: { method: string; headers: Record<string, string>; body?: string },
) => Promise<HttpResponseLike>;
