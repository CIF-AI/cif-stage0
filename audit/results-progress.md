# A dot that seeks what it is getting better at: results (1 January 2027)

Predictions were committed first, in 39353c1 (`PREDICTIONS-PROGRESS.md`). 1,000 worlds.
Rerun with `cargo run --release --example progress`.

| ID | Predicted | Result | Verdict |
|---|---|---|---|
| B1 | Learns more than the familiar-seeking dot | 100.0 against 48.4 | Held |
| B2 | Reaches a plateau | 0.00 points gained in the last 1,000 steps | Held |
| B3 | A new ability starts it learning again | 99.6% of the new ability known by step 10,000 | Held |
| C1 | The plateau is mastery, not being stuck | 100.0% known | Held |
| C2 | The familiar-seeking dot hardly touches the new ability | 0.0% | Held |
| C3 | No better than random in so small a world | 0.0 apart at step 5,000 | Held |

B1 to B3 are Barak's. C1 to C3 are Claude's.

**Correction, same day:** the score called "progress" here is really how often a button had
surprised the dot lately. A corrected score, surprises going down, gives the same verdicts on
B1 to B3 and C1 to C3. See `results-noise.md`.

## What it says
- Two flat lines can mean opposite things. One dot was flat because nothing was left to
  learn. The other was flat because it had stopped looking. Only a new ability told them
  apart: the first started again, and the second never pressed a new button once.
- It does NOT show that seeking progress is a better strategy. Pressing at random did as
  well before the new ability and learned it faster (348 facts known against 290, 250
  steps after it arrived). Seeking the new was fastest of all (429).
- A likely reason is that the progress seeker sticks with one improving button at a time.
  That was not tested.

## Limits
- Everything in this world can be learned. Seeking progress should matter most where some
  things can't be, which is the next test to run.
- Pressing at random when nothing is improving is part of our design, and it is what lets
  the dot find the new buttons.
- A longer memory of progress slows the restart (89.8% with the last 50 presses).

## Full results
| Seeks | World known at 5,000 % | Gained in the 1,000 steps before the new ability | New ability known at 10,000 % | Old facts known at 10,000 % | Steps to know 90% |
|---|---|---|---|---|---|
| the familiar | 48.4 ±0.4 | 0.00 | 0.0 ±0.0 | 48.4 | never (typical world) |
| nothing (random) | 100.0 ±0.0 | 0.00 | 100.0 ±0.0 | 100.0 | 800 (median) |
| the new | 100.0 ±0.0 | 0.00 | 100.0 ±0.0 | 100.0 | 500 (median) |
| progress (main) | 100.0 ±0.0 | 0.00 | 99.6 ±0.0 | 100.0 | 850 (median) |
| progress, window 10 | 100.0 ±0.0 | 0.00 | 99.9 ±0.0 | 100.0 | 850 (median) |
| progress, window 50 | 100.0 ±0.0 | 0.01 | 89.8 ±0.2 | 100.0 | 800 (median) |
| progress, by quarter of the board | 100.0 ±0.0 | 0.11 | 96.8 ±0.1 | 100.0 | 750 (median) |

Progress minus familiar at 5,000: +51.6 ±0.4. Progress minus random: +0.0 ±0.0.

Average facts known out of 512 (old, then old plus new)

| Step | Familiar | Random | New | Progress |
|---|---|---|---|---|
| 100 | 67 | 67 | 67 | 67 |
| 250 | 112 | 132 | 147 | 134 |
| 500 | 124 | 194 | 234 | 196 |
| 1000 | 124 | 240 | 256 | 237 |
| 1500 | 124 | 252 | 256 | 248 |
| 2000 | 124 | 255 | 256 | 253 |
| 3000 | 124 | 256 | 256 | 256 |
| 4000 | 124 | 256 | 256 | 256 |
| 5000 | 124 | 256 | 256 | 256 |
| 5250 | 124 | 348 | 429 | 290 |
| 5500 | 124 | 406 | 482 | 320 |
| 6000 | 124 | 466 | 506 | 373 |
| 7000 | 124 | 503 | 512 | 452 |
| 8000 | 124 | 510 | 512 | 494 |
| 10000 | 124 | 512 | 512 | 511 |

## Added later: the corrected score
| Seeks | World known at 5,000 % | Gained in the 1,000 steps before the new ability | New ability known at 10,000 % | Old facts known at 10,000 % | Steps to know 90% |
|---|---|---|---|---|---|
| surprises going down (added later) | 100.0 ±0.0 | 0.00 | 99.9 ±0.0 | 100.0 | 800 (median) |
