---
title: Pi
description: 'What anb setup writes for Pi: the extension that passes Pi''s events to anb, the skill and the block; the trust of the project; and what was not run.'
---

This page is for a team whose agent is Pi. Setup takes a repository as Pi's when it has `.pi/`, and `--agent pi` names it where the directory does not exist yet. The repository on this page is a small web shop whose instructions are in `AGENTS.md`.

No Pi session was run for this page. The extension anb writes was built against Pi 1.8.0, from Pi's extension page, `packages/coding-agent/docs/extensions.md` of [earendil-works/pi](https://github.com/earendil-works/pi) at commit `10abb0f`, read on 2026-12-04. The other facts about Pi on this page come from the documentation that the npm package `@earendil-works/pi-coding-agent` 1.8.0 ships, read on 2026-12-04. What Pi does with the extension in a real session has not been recorded.

<!-- fixture: agents-md -->

## Set up

<!-- output -->
```text
$ anb setup --agent pi
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
       Wrote .pi/extensions/agent-notebook.ts
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
$ cat .pi/extensions/agent-notebook.ts
// managed-by: anb
import { execFileSync } from "node:child_process";
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";

const hook = (ctx: ExtensionContext, event: object): { text?: string; notice?: string } => {
  const input = JSON.stringify({ ...event, session: ctx.sessionManager.getSessionId(), cwd: ctx.cwd });
  try {
    return JSON.parse(execFileSync("anb", ["hook", "--agent", "pi"], { input, encoding: "utf8" }) || "{}");
  } catch {
    return {};
  }
};

export default function (pi: ExtensionAPI) {
  let atStart = "";
  pi.on("session_start", async (event, ctx) => {
    // Pi passes its environment to the shell commands of the session, so the anb commands the agent runs know the session.
    process.env.ANB_SESSION = ctx.sessionManager.getSessionId();
    process.env.ANB_AGENT = "pi";
    const reply = hook(ctx, { event: "session_start", source: event.reason });
    atStart = reply.text ?? "";
    // Pi sets ctx.hasUI to false in its print and JSON modes, where no person watches.
    if (reply.notice && ctx.hasUI) ctx.ui.notify(reply.notice, "warning");
  });
  pi.on("session_compact", async (_event, ctx) => {
    atStart = hook(ctx, { event: "session_start", source: "compact" }).text ?? "";
  });
  pi.on("before_agent_start", async (event, ctx) => {
    const forPrompt = event.messageType === "user" ? (hook(ctx, { event: "prompt", prompt: event.prompt }).text ?? "") : "";
    const content = [atStart, forPrompt].filter(Boolean).join("\n\n");
    atStart = "";
    if (content) return { message: { customType: "agent-notebook", content, display: true } };
  });
  pi.on("tool_result", async (event, ctx) => {
    const text = hook(ctx, { event: "tool", tool: event.toolName, input: event.input }).text;
    if (text) return { content: [...event.content, { type: "text", text }] };
  });
}
```

The extension is anb's own file, known by its first line. It has no logic of its own: it passes each event to `anb hook --agent pi` and hands the text back to Pi. The session-start text is added as a message before the first prompt of the session and after a compaction; the text of a file is added to the result of the `read`, `edit` or `write` tool that touched it; the text of a message is added beside the message the person typed. At each session start the extension sets `ANB_SESSION` and `ANB_AGENT` in Pi's environment, which Pi passes on to the shell commands of the session.

## The files it leaves

| File | What it is |
|---|---|
| `.agent-notebook/config.toml`, `.agent-notebook/.gitignore` | the notebook's settings, and the line that keeps `local/` out of git |
| `.pi/extensions/agent-notebook.ts` | the extension |
| `.agents/skills/anb/` | the reference skill; Pi's skills page says that Pi finds `.agents/skills/` from the working directory through its parents, and stops at the root of the repository |
| `AGENTS.md` | the block between `<!-- agent-notebook:begin -->` and `<!-- agent-notebook:end -->`; Pi's configuration page says that Pi loads `AGENTS.md` and `CLAUDE.md` from the working directory and its parents |

## Before the extension runs

Pi's extension page says: "Project-local `.pi/extensions` entries load only after the project is trusted." Its security page says that Pi asks for a decision about project trust when it finds `.pi/extensions` or a project `.agents/skills`, and that the trust controls which project files Pi loads and does not limit what a tool call can do. Until the person trusts the project, neither the extension nor the skill loads, and the session receives nothing from anb. Pi loads `AGENTS.md` without the trust, so the block still tells the agent to run `anb context`.

## What a session sees

The notebook here holds the rule and the decision of the [Quickstart](../start/quickstart.md). Each command below gives `anb hook` an event as the extension sends it, and prints the reply the extension reads: `text` goes to the session.

<!-- run: anb add rule "Prices are integers in cents" --body "A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart." -->
<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." -->

<!-- output -->
```text
$ printf '%s\n' '{"event":"session_start","source":"startup","session":"p1"}' | anb hook --agent pi
{"text":"agent-notebook: no current task\n\nRules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.\n  Prices are integers in cents"}
$ printf '%s\n' '{"event":"tool","tool":"read","input":{"path":"src/cart.js"},"session":"p1"}' | anb hook --agent pi
{"text":"agent-notebook: 1 decision is bound to src/cart.js\n  decision  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total\nRead it before you change what it describes: .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md"}
$ printf '%s\n' '{"event":"tool","tool":"edit","input":{"path":"src/cart.js"},"session":"p1"}' | anb hook --agent pi; echo "exit $?"
exit 0
```

The read brought the decision, so the edit that follows brings nothing more: a record reaches a session once, until the session starts anew or is compacted. Of the reasons Pi gives `session_start`, `startup` and `new` start a session anew; `reload`, `resume` and `fork` keep what the session received.

## What was measured

Pi's extension page names no limit on the text an extension adds to a message or to a tool's result, so anb sets none in Pi. No measurement was made with Pi.

## One setting at a time

| To get | Change |
|---|---|
| only the session-start text | `delivery.first-touch = false` in `config.toml`, or `anb setup --agent pi --level session` |
| lines beside a message | `delivery.prompt = true` in `config.toml`, or in one machine's `local/config.toml` |
| no rules in the session text | `delivery.rules = "off"` in `config.toml` |
| more of the task's log when a session starts | `session-start.log-entries = 3` in `config.toml`, or in one machine's `local/config.toml` |

The extension passes every event on and `anb hook` honours the settings, so the file stays the same for every setting but the one that switches all three moments off, where setup removes it.

## Undo

<!-- output -->
```text
$ anb setup --remove
     Removed .pi/extensions/agent-notebook.ts
     Removed .agents/skills/anb/
     Removed the agent-notebook block from AGENTS.md
        Kept .agent-notebook/
```

`--remove` deletes the extension and takes out the skill and the block, and leaves the notebook.
