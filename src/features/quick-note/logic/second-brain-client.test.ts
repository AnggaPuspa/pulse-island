import { describe, expect, it } from "vitest";
import { listBanks, retainNote } from "./second-brain-client";
import type { FetchLike } from "./second-brain-types";

function mockFetch(handler: FetchLike): FetchLike {
  return handler;
}

describe("second brain mock client", () => {
  it("posts a retain payload to the selected bank", async () => {
    const calls: string[] = [];
    const fetchImpl = mockFetch(async (url, init) => {
      calls.push(`${init.method} ${url}`);
      expect(init.headers.Authorization).toBe("Bearer test-token");
      expect(init.body).toContain("ide baru");
      return { ok: true, status: 200, json: async () => ({ success: true }) };
    });
    await retainNote(
      { apiUrl: "https://brain.examplecorp.com", token: "test-token" },
      { bankId: "personal", content: "ide baru", context: "pulse-island" },
      fetchImpl,
    );
    expect(calls[0]).toContain("/v1/default/banks/personal/memories");
  });

  it("throws when the mock API is offline", async () => {
    const fetchImpl = mockFetch(async () => ({
      ok: false,
      status: 503,
      json: async () => ({}),
    }));
    await expect(
      retainNote(
        { apiUrl: "https://brain.examplecorp.com", token: "test-token" },
        { bankId: "personal", content: "ide", context: "pulse-island" },
        fetchImpl,
      ),
    ).rejects.toThrow(/503/);
  });

  it("reads bank ids from the list payload", async () => {
    const fetchImpl = mockFetch(async () => ({
      ok: true,
      status: 200,
      json: async () => ({ banks: [{ bank_id: "personal" }, { bank_id: "notes-md" }] }),
    }));
    await expect(
      listBanks({ apiUrl: "https://brain.examplecorp.com/", token: "t" }, fetchImpl),
    ).resolves.toEqual(["personal", "notes-md"]);
  });
});
