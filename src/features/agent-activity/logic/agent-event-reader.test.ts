import { describe, expect, it } from "vitest";
import { readAgentEvent } from "./agent-event-reader";
import { applyAgentEvent, expireStaleSessions, visibleErrorBadge } from "./agent-session-store";
import { AGENT_STALE_MS } from "./agent-constants";

describe("agent event reader", () => {
  it("reads a safe status payload", () => {
    const event = readAgentEvent(
      {
        agent: "cursor",
        sessionId: "abc",
        project: "pulse-island",
        status: "running",
        summary: "menulis tes",
      },
      1000,
    );
    expect(event.agent).toBe("cursor");
    expect(event.status).toBe("running");
  });

  it("rejects prompt or answer fields", () => {
    expect(() =>
      readAgentEvent(
        {
          agent: "cursor",
          sessionId: "abc",
          status: "running",
          prompt: "rahasia",
        },
        1,
      ),
    ).toThrow(/prompt/);
  });

  it("marks a silent running session inactive after the stale window", () => {
    const started = applyAgentEvent(
      [],
      readAgentEvent(
        { agent: "codex", sessionId: "s1", project: "demo", status: "running" },
        0,
      ),
    );
    const expired = expireStaleSessions(started, AGENT_STALE_MS + 1);
    expect(expired[0]?.status).toBe("inactive");
  });

  it("keeps an error session visible for the compact badge", () => {
    const sessions = applyAgentEvent(
      [],
      readAgentEvent(
        { agent: "claude-code", sessionId: "err-1", project: "demo", status: "error", summary: "gagal" },
        10,
      ),
    );
    expect(visibleErrorBadge(sessions)?.sessionId).toBe("err-1");
  });
});
