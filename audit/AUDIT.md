# Audit of the Stage 0-8 experiment (1 January 2027)

Original code: 1d2b19d. All 114 original tests pass and nearly every documented
number that was rerun reproduces. The problems are in what the numbers were taken to mean.

## What was being tested
Can a program with no knowledge, teacher or reward learn its world, and what is
the least it must start with? The claim: five built-in abilities are sufficient.

## Problems found
1. The 91.7% was frozen. Windows were kept per action, so old results stayed for
   actions no longer used. Exam score for the same run: 72% (40-seed mean 76.9%).
2. None of the five abilities had been removed in the original ablations.
   `self_caused` is never read; the signal/noise prior exists only in comments.
3. Stage 4's 73.6% collapse mixes two things: full-grid scoring also requires
   guessing the other dot's random move. On the exam the loss is 27 points, not 74.
4. "Memory matters more with noise" comes from the agent getting stuck when there is
   no noise. With random actions, memory's advantage shrinks as noise grows.
5. Goals touched before drift pushed the dot away were not counted. Seed 42, greedy
   under drift: 432 goals, not 10. Planner: 7, not 3.
6. Stage 6's 10x10 planner failure was not search depth: depth 18 also got 4 goals.
   The Stage 7 change to rules.rs fixed it (738 goals in 5000 steps). Mechanism not pinned down.
7. Ties are broken by HashMap order in rules.rs and planner.rs, so some Stage 6-8
   runs differ between identical commands. NOT FIXED.

## Predictions against results (40 seeds; full table in results.md)
| ID | Result | Prediction |
|---|---|---|
| P1a cannot tell squares apart | 76.9 -> 6.5 | Held |
| P1b no nearest-match guess | 76.9 -> 76.9 | Held: that part does nothing here |
| P2a signal/noise as written | No code exists | Held: untestable |
| P2b latest outcome, not majority, 20% noise | 75.9 -> 64.9 | Held |
| P3a self_caused tag | Never read | Held: does nothing |
| P3b other dot not ignored, step 1000 | 99.3 -> 67.0 | Held |
| P4 nothing stored | 0 | Held, true by definition |
| P5a no predictability-seeking | 76.9 -> 100 | Held: removing it HELPS |
| D1 seeking, never cools | 100 | Held: needs seeking AND cooling |
| D2 noise does not rescue | 75.9 (20%), 68.3 (50%) | Held |
| D3 full curiosity | 100 | Held |
| D4 steady rise with curiosity | 76.9 to 100, no step down | Held |
| D5 recent minus exam | 23.1 for seekers, 0 for curious | Held |
| D6 8x8 gap larger | 52.0 against 23.1 | Held |

"These five are needed" is FALSIFIED: the fifth can be removed and learning improves.

## Harder test: a neural network instead of a memory table
Predictions: PREDICTIONS-NEURAL.md (committed at c0a3d30, before the runs).
Results: results-neural.md. 40 seeds each.

| ID | Result | Prediction |
|---|---|---|
| N1 (main) | Seeking 91.2, random 100. Gap 8.8, and 10 was required | **FAILED** |
| N2 | Recent score beats exam by 8.8, and 15 was required | **FAILED** |
| N3 | Seeking without cooling: 100 | Held |
| N4 | Gap with the generalising network: 1.4 | Held |
| N5 | No practice of old memories: seeking ends at 17.0 after a best of 29.9; random ends at 100 | Held |
| N6 | One random row: seeking the unsure still scores 99.9 | **FAILED** (it spent 58% of its time there against 20%, but learned the rest anyway) |
| N7 | Seeking the unsure, no random row: 100 | Held |

By the rule written in advance, the discovery at its original size belongs to the
memory table. What survives is narrower: seeking the familiar and settling still costs
a network some knowledge (gap 8.8, 95% interval 7.2 to 10.4), little when it can
generalise, and nearly everything when it cannot revisit old experience: it then
scores 99.6 on recent guesses and 17.0 on the exam. That last result was predicted in
direction, not in size, and deserves its own test.

## Limits
- Every prediction held. They were written after the first audit, so this is a mild
  test, not a severe one.
- P2b and P3b test stand-ins, not the abilities as originally written.
- Toy world, one learner design. The exam covers plain physics only, not drift.
- Follow-up added after P3b: with random presses, NOT ignoring the other dot still
  reaches 98.7. Most of the P3b loss at step 5000 comes from seeking.
- The first audit said the self-model added almost nothing (99.6 against 100). That used
  a score covering only chosen actions: the same flaw as item 1. Corrected here.
- Seeking the predictable leading to a dead end is a known idea (the "dark room
  problem", Friston, Thornton and Clark 2012, doi 10.3389/fpsyg.2012.00130).

## Rerun
    cargo test --release
    cargo run --release --example falsify
`--legacy-goals` restores the old goal counting. first_audit_harness.rs.txt is kept as
a record; it needs a small patch to world.rs and does not build here.
