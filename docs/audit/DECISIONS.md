## ADR-0001 — The web build is a *streaming test harness*; the product is a desktop app

*Status: accepted · Date: 2026-12-05 · Supersedes nothing*

### Context

Slime Surge has been developed as a Rust workspace with four crates (`slime-core`, `slime-render`,
`slime-app`, `slime-wasm`) plus a hand-written HTML/CSS/JS shell. In practice the only thing that
was ever *played* is the web build, driven by a CI loop that recompiles everything and commits a new
`slime_surge.wasm` back to git on every push. The user's intent (this ADR's source) is:

> The actual app is meant to be a desktop app. The website is only for me to actually test it without
> downloading/recompiling/git every time — it's streaming the actual game to the browser.

That is a different product definition from "web game with a Rust core". It changes where the work
goes: the desktop shell becomes a first-class deliverable (window, input, packaging, updater,
audio device, GPU/software renderer choice, local saves), and the web build becomes a *thin,
always-fresh mirror* of the same binary — not the product.

### Decision

1. **Desktop is the reference platform.** Every feature must first be true on `slime-app` running
   natively (Windows/macOS/Linux, no browser engine). If a feature only works in the web harness,
   it is unfinished.
2. **One simulation, three *presenters*, one renderer — and WASM is not a platform we design for.**
   `slime-core` is platform-agnostic and deterministic (fixed-step). `slime-render` produces pixels.
   The desktop app, the headless CI renderer and the browser harness are all *presenters* of that
   same buffer; none of them re-implements drawing. Browser/WASM exists **only** so the owner can
   play the latest build without a local toolchain — it is a debug viewer, not a product target.
   It must never dictate architecture, dependencies, PR priorities or performance budgets. When a
   choice is "easier on WASM" vs "right for the desktop app", the desktop app wins.
3. **The web build is a CI-generated streaming harness.** Its job is: the user opens the preview,
   plays the latest `main`, with no local toolchain. It must therefore be:
   * built *only* by CI (never committed by hand),
   * versioned & labelled on screen (`build 2026-12-07 · commit abc1234` — see the in-game badge),
   * self-updating: when a new CI build lands, the harness reloads once
     (`?build=<hash>` scrape + `location.reload()`), so "test without recompiling" holds,
   * honest about being the same binary: the harness must show **the desktop app's own frame
     output** (the same software-rendered RGBA buffer) — which it already does — and must not
     re-implement gameplay in JS. JS is only shell/input/audio.
4. **No gameplay logic in JS, ever.** The current `web/js/*.js` contains only shell/menu/save/audio;
   that rule is now explicit: any logic that changes the outcome of a match belongs in `slime-core`
   and is reached via the `wasm_*` ABI.
5. **`ci-out/` stops being a git mailbox.** The current loop commits ~5.5 MB of PNGs + 1.7 MB of
   wasm per run. Replace with **GitHub Actions artifacts** + one *release* channel for the harness
   (`gh release` / Pages). Keep exactly one "latest known good" wasm in the repo for preview
   hosting, or better: serve it from the artifact. See roadmaps.

### Consequences

* **Positive:** the desktop binary gets real engineering (windowing, input, saves, packaging,
  performance targets measured in milliseconds not vibes). The harness becomes trustworthy
  ("it is literally the same sim"). CI history stops bloating.
* **Cost:** a native windowing/rendering backend must be chosen and maintained (see
  `DESKTOP_ARCHITECTURE.md` §2). Today `slime-app` has **no window at all** — it is a headless
  `tiny-skia` + screenshot binary. That is the single biggest actual gap in "it's a desktop app".
* **Risk:** if the renderer diverges between native and WASM, "test on web" stops predicting the
  desktop. Mitigated by golden frame hashes computed in CI on both targets (see `OPTIMIZATION.md`
  §P0-3 and `TESTING.md`).

### Alternatives considered

| Option | Why rejected |
| --- | --- |
| Ship the web build as the product (Electron/Tauri wrapper) | It's a 2013-era game; a 60–100 MB webview + JS shell is worse than a 5–10 MB native binary, and the sim already is Rust. Also blurs the "desktop app" intention. |
| Keep committing `ci-out/` | History grows ~7 MB/run; the repo is already 10.6 MB of generated files. Unacceptable long-term. |
| Rewrite gameplay in JS/TS and drop Rust | Loses the deterministic sim + tests + the exact rules already implemented and verified; would be a full rewrite for no gain. |