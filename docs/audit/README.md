# Slime Surge — Jelly Go Parity Audit

This folder is the **single source of truth** for the "make Slime Surge (almost) identical to Jelly Go,
but desktop-native, faster, smoother and more fun — without copying protected assets" project.

| File | What it is |
| --- | --- |
| [ROADMAP.md](./ROADMAP.md) | The 15-step plan (visual + mechanical + performance + fun), with acceptance criteria. **This is the TODO list.** |
| [OBSERVATIONS.md](./OBSERVATIONS.md) | Append-only logbook. Every step of the roadmap records what was actually observed/measured there. Never rewrite history — append. |
| [BASELINE.md](./BASELINE.md) | Current measured baseline of this repo: sizes, build, tests, render timings, asset usage, known defects. Frozen snapshot, update only when a new baseline is established. |
| [JELLY_GO_REFERENCE.md](./JELLY_GO_REFERENCE.md) | What Jelly Go *is* and how it behaves, and the important distinction between (a) mechanics (not copyrightable) and (b) expression (art, audio, names, layouts — must not be copied). |

## Working agreement

1. **One step at a time, in order.** A step is "done" only when its acceptance criteria in
   `ROADMAP.md` are met *and* a new entry exists in `OBSERVATIONS.md` describing what changed,
   what was measured, and what surprised us.
2. **Numbers, not vibes.** Every "smoother / more optimised" claim in the roadmap must point at a
   measured number (frame ms, wasm bytes, RNG-hash match, test count).
3. **The game runs on `desktop` (native Rust app), `web` (WASM), and headless (CI renderer).**
   Any parity change has to give identical simulation results on all three — the CI renderer is the
   referee.
4. **Don't get sued.** We copy *rules and feel*, never *files*. See `JELLY_GO_REFERENCE.md` §
   "Clean-room rules" before touching art, audio or level data.

## Where the code actually lives (answer to "tandah the code lives in a branch rather than main")

At the start of this session the `main` branch contained only a one-line README. The real game
(~13.3k lines of Rust + JS) lives on:

* `origin/arena/c262d4ee-slime-surge` — the branch that all previous work landed on,
  tip `b305e30` ("ci: update build logs, screenshots, and wasm bundle").
* That branch was merged into this session's branch (`arena/baafb38c-slime-surge`, merge commit
  `4ba6f2c`) so the audit and the game code sit side by side. `main` is still untouched.
* To get it onto `main`, open a PR from this branch (or fast-forward `main` to the c262 tip).
  From here on, this branch is the integration branch.
