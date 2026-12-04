// managed-by: anb
import { execFileSync } from "node:child_process";
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";

const hook = (ctx: ExtensionContext, event: object): string => {
  const input = JSON.stringify({ ...event, session: ctx.sessionManager.getSessionId(), cwd: ctx.cwd });
  try {
    return execFileSync("anb", ["hook", "--agent", "pi"], { input, encoding: "utf8" });
  } catch {
    return "";
  }
};

export default function (pi: ExtensionAPI) {
  let atStart = "";
  pi.on("session_start", async (event, ctx) => {
    // Pi passes its environment to the shell commands of the session, so the anb commands the agent runs know the session.
    process.env.ANB_SESSION = ctx.sessionManager.getSessionId();
    process.env.ANB_AGENT = "pi";
    atStart = hook(ctx, { event: "session_start", source: event.reason });
  });
  pi.on("session_compact", async (_event, ctx) => {
    atStart = hook(ctx, { event: "session_start", source: "compact" });
  });
  pi.on("before_agent_start", async (event, ctx) => {
    const forPrompt = event.messageType === "user" ? hook(ctx, { event: "prompt", prompt: event.prompt }) : "";
    const content = [atStart, forPrompt].filter(Boolean).join("\n\n");
    atStart = "";
    if (content) return { message: { customType: "agent-notebook", content, display: true } };
  });
  pi.on("tool_result", async (event, ctx) => {
    const text = hook(ctx, { event: "tool", tool: event.toolName, input: event.input });
    if (text) return { content: [...event.content, { type: "text", text }] };
  });
}
