import type { FetchLike, RetainRequest, SecondBrainConfig } from "./second-brain-types";

const BANK_ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9_.-]{0,127}$/;
const MAX_NOTE_CHARS = 4000;

export function validateRetainRequest(request: RetainRequest): void {
  if (!BANK_ID_PATTERN.test(request.bankId)) {
    throw new Error(`Bank tujuan tidak valid: ${request.bankId}.`);
  }
  const content = request.content.trim();
  if (content.length < 1 || content.length > MAX_NOTE_CHARS) {
    throw new Error(`Catatan harus 1-${MAX_NOTE_CHARS} karakter, diterima ${content.length}.`);
  }
}

export async function retainNote(
  config: SecondBrainConfig,
  request: RetainRequest,
  fetchImpl: FetchLike,
): Promise<void> {
  validateRetainRequest(request);
  if (!config.apiUrl.trim()) {
    throw new Error("Alamat Second Brain belum diatur.");
  }
  const url = `${trimSlash(config.apiUrl)}/v1/default/banks/${encodeURIComponent(request.bankId)}/memories`;
  const response = await fetchImpl(url, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${config.token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({
      items: [
        {
          content: request.content.trim(),
          context: request.context,
          tags: ["pulse-island"],
          update_mode: "append",
        },
      ],
      async: true,
    }),
  });
  if (!response.ok) {
    throw new Error(`Second Brain menolak catatan dengan HTTP ${response.status}.`);
  }
}

export async function listBanks(
  config: SecondBrainConfig,
  fetchImpl: FetchLike,
): Promise<string[]> {
  const url = `${trimSlash(config.apiUrl)}/v1/default/banks?limit=100`;
  const response = await fetchImpl(url, {
    method: "GET",
    headers: { Authorization: `Bearer ${config.token}` },
  });
  if (!response.ok) {
    throw new Error(`Daftar bank gagal dimuat, HTTP ${response.status}.`);
  }
  return readBankIds(await response.json());
}

function readBankIds(payload: unknown): string[] {
  if (!payload || typeof payload !== "object") {
    return [];
  }
  const banks = (payload as { banks?: unknown }).banks;
  if (!Array.isArray(banks)) {
    return [];
  }
  return banks
    .map((bank) => (bank && typeof bank === "object" ? (bank as { bank_id?: unknown }).bank_id : ""))
    .filter((id): id is string => typeof id === "string" && id.length > 0);
}

function trimSlash(url: string): string {
  return url.replace(/\/+$/, "");
}
