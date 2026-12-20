# Build progress rubric

Agents use this file to score **overall product progress** for every lead handoff in `COMS.md`. The owner sees the same bar in plain language in the chat reply. Nathan does not need to read this file; the numbers live in the newest handoff.

## Overall formula

| Level | README §12 name | Weight | How to score |
| --- | --- | ---: | --- |
| 0 | Scaffold | 5% | 100 when `./start.sh`, `./check.sh`, and Level 0 checklist pass |
| 1 | One driver sealed | 15% | 100 when Level 1 complete (CHK-E2E-1 included) |
| 2 | Two-way vented | 25% | 100 when Level 2 complete (CHK-E2E-2 included) |
| 3 | Novel geometry & advanced | 50% | Mean of the ten track scores below |
| 4 | Real speakers / import loop | 5% | 0 until owner scoping starts; then partial |

**Overall %** = `0.05×L0 + 0.15×L1 + 0.25×L2 + 0.50×L3 + 0.05×L4` (round to nearest whole percent).

Levels 0–2 are **100** on `main` today unless the README §12 definition regresses.

## Level 3 track scores

Score each track **0–100**. Use the README §12 bullet lists for that track as the checklist. `partial` work is any integer (e.g. 85), not only 50.

**L3 %** = average of tracks **A through I** (nine rows). **E2E** is reported separately; it does not change L3 % but must be named in the handoff (e.g. CHK-E2E-3 folded-line ignored test, rear-panel browser test).

| Track | README §12 focus | Score % | Notes (update every handoff) |
| --- | --- | ---: | --- |
| A | Undo/redo; design history | 0 | Not started |
| B | Materials catalog; stale prices; alt vendors | 85 | Stale-price warnings ship; alternative vendors per part open |
| C | Lines, chambers, fill, PR, DML, room, walls | 88 | PR Map/Cap/Rap not in FDTD; some panel/import wall gaps |
| D | Internal & exterior 3D; BEM; wave views; room bass FDTD | 82 | BEM CHK-BEM-1…10 on `main`; optional high-ka lit-gap; bass room FDTD open |
| E | Inside editor; `revolved` / `loft`; mounts | 95 | Printability warnings partial |
| F | FIR; linear-phase; export; C7; play FIR | 100 | As built |
| G | C5, C6, C10 | 100 | As built |
| H | Audible limits; room in listen mode | 75 | Room estimate on page; listen/limit polish partial |
| I | Generator; CTA/Olive target; optimizer breadth; FDTD finalists | 86 | Where-the-money-matters view ships (`compare.money`). Front+back woofer families on `main`. Still open: optimizer partitions, broader generator |

**Current L3 mean:** (0+85+88+82+95+100+100+75+86) / 9 ≈ **79%**
**Current overall:** 5+15+25+39.5+0 ≈ **85%**

## Progress bar (copy into every lead handoff)

Use a **20-character** bar. Filled `█`, empty `░`. Count of filled chars = `round(overall% / 5)` (clamp 0–20).

```markdown
**Progress:** 85% overall · Level 3 ≈ 79%
`[█████████████████░░░] 85%`

| Level | Done |
| --- | ---: |
| 0 Scaffold | 100% |
| 1 One driver | 100% |
| 2 Two-way | 100% |
| 3 Novel / advanced | 79% |
| 4 Real speakers | 0% |

**E2E-3:** `rear-panel` covered (browser + engine); `folded-line` all three models via ignored `cargo test` — promote into default check when stable.
```

Recompute the bar when track scores or queue items change. If only documentation moved, still refresh **Notes** when the open queue changed.

The rotary array (README 2.7) is a playground experiment beside these tracks. It does not change the Level 3 mean.

## Owner-facing one-liner

In the chat reply (plain language), repeat the bar and one sentence, for example:

> About **85%** of the full lab spec is in place — Levels 0–2 are done; Level 3 is roughly **four-fifths** there; Level 4 (matching real built speakers) has not started.

## See also

- Paste blocks: [`docs/new-chat.md`](new-chat.md)
- Handoff board: [`COMS.md`](../COMS.md)
- Spec levels: [`README.md`](../README.md) §12