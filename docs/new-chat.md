# New chat — handoff package

Paste one of the blocks below into an agent chat. Each session starts with no memory; the repo (`COMS.md`, `STATUS.md`, this file) is the link between chats.

## First session (repo not attached yet)

**Cursor cloud or Claude (lead):**

```text
Work on my GitHub repository dookieblaster-ops/seatlock-listening-lab. Attach it, then Check COMS.md.
```

## Continue development (repo already attached)

Use this when the same chat should keep going, or when you opened a **new** chat but already attached the repo. It is stricter than a bare **Go** — the agent re-reads the handoff, checks, queue, and progress bar.

```text
Continue Seatlock Listening Lab development.

Follow COMS.md standing rules for “Check COMS.md”:
1. Fetch all remote branches and pull main.
2. Read README §1–4 and §12, STATUS.md, and the newest handoff at the top of COMS.md (including the progress bar).
3. If checks are stale or you changed physics/UI, run tools/cloud-check.sh (same steps as ./check.sh).

Work the first open queue item in that handoff. Do not ask whether to continue an unfinished item.

Before you stop: make STATUS.md true; update track scores and the progress bar per docs/progress-rubric.md; post a new lead handoff at the top of COMS.md with the bar; commit and push main.

Reply to me in plain language with the progress bar and what I can do now that I could not before.
```

**Short continue (same chat, checks already green, tiny follow-up):**

```text
Go — continue the COMS queue; refresh the progress bar in the handoff if the queue or Level 3 track scores moved.
```

## Helper session

Only when the lead posted an assignment addressed to you in `COMS.md`:

```text
Work on my GitHub repository dookieblaster-ops/seatlock-listening-lab. Attach it, then Check COMS.md — helper role.
```

Helpers do not update the overall progress bar unless the lead asks; they hand off on their branch.

## What the session reads first

1. `README.md` — specification (§1–4 and §12 always; then the part you touch)
2. `STATUS.md` — what exists, decisions, pitfalls
3. `COMS.md` — newest handoff (queue + **progress bar**)
4. `docs/progress-rubric.md` — how to score and format the bar
5. `docs/wiki/Home.md` — software map (articles for parts you change)

`AGENTS.md` loads the README, STATUS, COMS, and wiki home for Claude Code automatically.

## What “done” looks like for a lead turn

- First open item in the newest COMS handoff worked or clearly blocked with a `COMS` question
- `STATUS.md` true for anything you touched
- **Progress block** in the new handoff (see `docs/progress-rubric.md`)
- New handoff at the top of `COMS.md`; commit and push `main`
- Owner reply: two or three plain sentences plus the progress bar
- After that item (or when the chat is long): continue vs wrap per README §1.4; if wrap, point the owner at the **First session** or **Continue development** paste above

The live queue is only in the newest `COMS.md` handoff — not duplicated here.

Older COMS threads: `docs/coms-archive.md`.