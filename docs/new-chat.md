# New chat — handoff package

Paste one of the blocks below into a **new** agent chat. The session has no memory of older chats; everything it needs is in the repository.

## Cursor cloud (lead)

```
Work on my GitHub repository dookieblaster-ops/seatlock-listening-lab. Attach it, then Check COMS.md.
```

After the first turn, **Go** continues the newest handoff without re-asking.

## Claude (lead)

```
Work on my GitHub repository dookieblaster-ops/seatlock-listening-lab. Attach it, then Check COMS.md.
```

Same as Cursor. Lead sessions push to `main` (README 1.4).

## What the new session must read first

1. `README.md` — specification (sections 1–4 and 12 always; then the part you touch)
2. `STATUS.md` — what exists, decisions, next steps summary
3. `COMS.md` — newest handoff at the top of the active thread (start here)
4. `docs/wiki/Home.md` — living software map (read articles for parts you change)

`AGENTS.md` loads those three for Claude Code automatically.

## Current queue (2026-11-29)

After **Check COMS.md** / **Go**, the newest handoff says to continue from the first open item:

1. Optional high-ka lit-gap only if it blocks; Criton leftovers only if a source appears
2. Optional: second backup remote URL / protect `main` (GitHub Pro on this private repo — skip is fine)
3. Deeper generator / PR Map/Cap/Rap in FDTD (leave labeled) / other Level 3 remainder

Already in on `main`: L3 optimizer driver choice / build-stock (≥9 mm sheet; foam skipped; combo-capped #57) / free proportions / internal elements (sealed cross-brace + sourced fill; partitions deferred); C6; C5; C10; duct-mounted drivers; passive radiators; loft; waveguide loops; FIR; 3D wave views; Dayton exciters; chamber `fill`; printed PLA η = 0.075; soft TPU loss still Irvine 0.10; preference score; BEM CHK-BEM-1…10; Criton / C-Note; living wiki.

## What “done” looks like for a lead turn

- Work the first open queue item in the newest COMS handoff
- Keep `STATUS.md` true
- Post a new handoff at the top of `COMS.md`
- Commit and push `main`
- Reply to the owner in two or three plain sentences (what works, what is next)
- After that item (or when the chat is long): decide continue vs wrap (README 1.4 / COMS standing rules). If wrap is better, say so and stop; the owner pastes this file into a new chat.

Older COMS threads live in `docs/coms-archive.md`.
