## RISKS — ranked, with mitigations and tripwires

"Tripwire" = the observable signal that tells us the risk is materialising, *before* it's expensive.

| # | Risk | Likelihood | Impact | Mitigation | Tripwire |
| --- | --- | --- | --- | --- | --- |
| R1 | **Legal:** derivation trace in repo (levels "extracted from Jelly Go", AS3 symbol names, "exact" claims) invites a DMCA/cease-and-desist | Medium | High (project-ending) | Phase A Step 2 clean-room pass; keep `JELLY_GO_REFERENCE.md` rules; never ship original assets; different trade dress | anyone greps `jelly go` in code and finds hits |
| R2 | **Desktop app never lands** (stays a headless screenshot binary + web harness) | Medium | High | Phase D dedicated; `winit`+`softbuffer` minimal first milestone (D-1) in the first implementation phase | no window in 2 weeks of implementation |
| R3 | **Native/WASM drift** — "test on web" stops predicting desktop | Medium | High | P0-3 referee + golden hashes on both targets; unified input enum | parity CI failure |
| R4 | **Perf regression creep** — each feature adds 0.3 ms "just this once" | High | Medium | P0-5 F3 overlay + P0-6 CI guards + ledger rows required | any ledger row missing "after" numbers |
| R5 | **Scope explosion from the enhancement list** (E10–E18) before base polish | High | Medium | Phase gates; Classic ruleset frozen; enhancements behind `Ruleset::Enhanced`; backlog discipline | roadmap steps skipped / # of open WIP items > 3 |
| R6 | **AI model work derails the game** (months of ML with no felt gain) | Medium | Medium | Rungs 1–3 (heuristics + booster) ship first and independently; model is *optional content*, lazily loaded; blind human eval gates each rung | model training running with no playable Rung 3 |
| R7 | **Art direction flip-flop** (redoing creatures repeatedly) | Medium | Medium | Lock the art target with 6 concept frames + a written approval before Phase B implementation | > 2 major revisions of the same asset |
| R8 | **Font/asset licensing** (accidentally shipping a non-OFL font or a ripped background) | Low | High | Asset manifest with license + source per file (`assets/LICENSES.md`); CI check that all assets are listed | asset without a license row |
| R9 | **CI-only development loop** bottlenecks everything (~40 s round-trip, no local cargo) | High (sandbox) | Medium | One-command dev loop (Step 3) for machines with Rust; in this sandbox keep CI but batch changes and use `--render-level` fast paths | > 15 CI runs per day |
| R10 | **`ci-out/` git bloat** slows clones and history | High | Low-Med | Move artifacts out of git (Phase A step); keep repo < 20 MB | repo > 25 MB |
| R11 | **Determinism breaks via libm trig differences** across platforms | Medium | Medium | LUT trig (P2-4) + only IEEE-exact ops in hashed state; hash at action level for AI model | parity mismatch on different OS runners |
| R12 | **Save corruption / migration bugs** lose progression | Low | High | atomic writes (write temp + rename), backup file, versioned migration tests | any save-related bug report |
| R13 | **WASM panic bricks the harness** (no catch_unwind in wasm) | Medium | Medium | Avoid panicking code paths; validate all inputs; wrap exported fns in `catch_unwind`-style guards (panic=abort means abort — so validation is the only defence); add fuzz L9 | a white screen after a stray input |
| R14 | **Audio stutter / first-click silence** | Medium | Low | decode in background thread at boot; manifest preload; capped voices; test on integrated audio | first SFX delayed |
| R15 | **Accessibility treated as an afterthought** (retrofit is 3× cost) | Medium | Medium | V04/V19 and U11 in Phase B/C, not later; golden screenshots include CB palettes | first palette work scheduled after Phase E |
| R16 | **Desktop packaging friction** (SmartScreen/notarisation/iGPU drivers) | Medium | Medium | portable ZIP first; document unsigned-run steps; software renderer avoids GPU driver issues entirely | no downloadable artifact by Phase D end |
| R17 | **"Almost identical" legal reading** — some jurisdictions treat game *look-and-feel* differently | Low | High | Distinct trade dress, own name/characters/art/audio; mechanics only; keep the clean-room log | screenshots visually confusable with the original |
| R18 | **Overfitting AI to our bots** → feels robotic in human play | Medium | Medium | human replay data (opt-in) + blind human eval, not just bot Elo | evaluators rate "robotic" > "human" |
| R19 | **One-person bus factor / agent context loss** | High | Medium | These docs *are* the mitigation: roadmap, observations, decisions, specs. Every session starts by reading the last observation entry | a session asks "what were we doing?" |
| R20 | **Level data licensing** (auto-generated tables may encode original layouts) | Medium | High | Phase A step 2: re-author levels from *observable gameplay* (video/screenshots), not extracted coordinates; keep a per-level authoring note | level coordinates match extracted dumps bit-for-bit |

### Escalation policy

* Any R1/R17/R20 signal → stop feature work, do the clean-room pass, document in OBSERVATIONS.
* Any R3/R11 signal → freeze merges until parity is green.
* R4/R5 signals → roadmap review (this file + ROADMAP_V2) before the next commit.