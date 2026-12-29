import { describe, expect, it } from "vitest";
import { readAgentEvent } from "./agent-event-reader";
import { applyAgentEvent, expireStaleSessions, summarizeHomeAgents, visibleErrorBadge } from "./agent-session-store";
import { AGENT_STALE_MS } from "./agent-constants";
import type { AgentSession } from "./agent-types";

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

describe("summarizeHomeAgents", () => {
  const make = (agent: AgentSession["agent"], status: AgentSession["status"], summary = ""): AgentSession => ({
    agent, sessionId: `${agent}-${status}`, project: "pulse-island", status, summary, startedAtMs: 0, updatedAtMs: 1,
  });

  it("summarizes approval, question, working, multiple, idle/done, and empty", () => {
    expect(summarizeHomeAgents([])).toEqual({ label: "Tidak ada", active: false, tone: "muted" });
    expect(summarizeHomeAgents([make("antigravity", "working", "Menganalisa grok.rs")])).toEqual({
      label: "antigravity · Menganalisa grok.rs", active: true, tone: "accent",
    });
    expect(summarizeHomeAgents([make("antigravity", "working", "PreInvocation")]).label).toBe("antigravity · Berjalan");
    expect(summarizeHomeAgents([make("antigravity", "working"), make("grok", "running")])).toEqual({
      label: "2 aktif · antigravity, grok", active: true, tone: "accent",
    });
    expect(summarizeHomeAgents([make("claude-code", "approval"), make("antigravity", "working")])).toEqual({
      label: "claude-code · Perlu izin", active: true, tone: "warning",
    });
    expect(summarizeHomeAgents([make("claude-code", "question")])).toEqual({
      label: "claude-code · Menunggu jawaban", active: true, tone: "accent",
    });
    expect(summarizeHomeAgents([make("antigravity", "done")])).toEqual({
      label: "antigravity · Selesai", active: false, tone: "muted",
    });
    expect(summarizeHomeAgents([make("antigravity", "idle")])).toEqual({
      label: "antigravity · Siap", active: false, tone: "muted",
    });
  });
});
