# A world with a part that can't be learned: results (1 January 2027)

Predictions were committed first, in 115a7ab (`PREDICTIONS-NOISE.md`). 1,000 worlds.
Rerun with `cargo run --release --example noise`.

| ID | Predicted | Result at step 1,000 | Verdict |
|---|---|---|---|
| B1 | New beats progress | +7.37 ±0.25 points | Held |
| B2 | Random beats progress | +1.33 ±0.32 points | Held |
| B3 | Random comes first (he was unsure) | Third. New and surprise were both ahead | Failed |
| C1 | Surprise gets caught: over half of its first 1,000 steps in the static | 54.7% | Held |
| C2 | Surprise comes last | Second at step 1,000. Last of the four only by step 5,000 | Failed |
| C3 | New comes first | 100.0%, clearly above the rest | Held |
| C4 | Progress beats random | Random was ahead | Failed |

B1 to B3 are Barak's. C1 to C4 are Claude's. B2 and C4 were opposites, and Barak's held.

## What it says
- "New" can mean two things. "I have tried this least" stops applying to static after
  enough tries. "This surprised me" never does. The surprise seeker spent 90.9% of its 5,000
  steps in the static and never learned the last 2.4% of the rest.
- The surprise seeker did well early because surprise is a good guide while most surprises
  are lessons. That changed as the real lessons ran out.
- The progress seeker was not caught by the static, as the theory says. But avoiding the
  trap did not make it faster than random.

## Correction to the last experiment
`progress.rs` measured how often a button had surprised the dot lately, and called it
progress. In this world that score does badly: 73.5% at step 1,000 and stuck at 73.8%.
So `progress.rs` now has an extra row that measures surprises going down. Its original rows
are unchanged. With the corrected score the earlier conclusions stand: 100.0% known before
the new ability, 99.9% of the new ability learned, and still a little slower than random
just after it arrived (335 facts against 348 at step 5,250).

## Limits
- The learning-progress score is one simple version: a quarter of the board at a time, over
  20 presses. Inside a quarter it has no preference, so it moves at random there. A finer
  score might do better. Windows of 10 and 50 presses gave similar results.
- The world is small, and one look is enough to learn a fact. Seeking progress may matter
  more where things take practice, or where there is too much to try everything. Not tested.
- All dots look one step ahead, which the earlier experiments did not do.

## Full results
| Dot | Learnable world known at 1,000 % | At 5,000 % | First 1,000 steps in the static % | All 5,000 % | Steps to know 90% (median) |
|---|---|---|---|---|---|
| random | 94.0 ±0.2 | 100.0 ±0.0 | 25.1 ±0.5 | 25.0 ±0.2 | 800 |
| new (least tried) | 100.0 ±0.0 | 100.0 ±0.0 | 24.6 ±0.1 | 24.9 ±0.0 | 400 |
| surprise | 97.5 ±0.2 | 97.6 ±0.2 | 54.7 ±0.3 | 90.9 ±0.1 | 550 |
| progress | 92.6 ±0.3 | 100.0 ±0.0 | 20.4 ±0.4 | 23.7 ±0.2 | 850 |
| recent surprises, by button (the old score) | 73.5 ±0.6 | 73.8 ±0.6 | 44.1 ±1.0 | 88.5 ±0.2 | never |
| progress, window 10 | 92.7 ±0.3 | 100.0 ±0.0 | 21.0 ±0.4 | 23.9 ±0.2 | 850 |
| progress, window 50 | 91.9 ±0.3 | 100.0 ±0.0 | 19.1 ±0.4 | 22.9 ±0.2 | 850 |
| surprise, static with 2 pictures | 99.7 ±0.1 | 100.0 ±0.0 | 42.1 ±0.4 | 54.4 ±0.4 | 500 |
| progress, static with 2 pictures | 90.8 ±0.3 | 100.0 ±0.0 | 26.6 ±0.5 | 37.0 ±0.3 | 900 |

Paired differences at step 1,000, in points

- new (least tried) minus progress: +7.37 ±0.25
- random minus progress: +1.33 ±0.32
- random minus new (least tried): -6.05 ±0.24
- random minus surprise: -3.59 ±0.33
- new (least tried) minus surprise: +2.46 ±0.21
- progress minus surprise: -4.91 ±0.32

Learnable facts known, out of 192

| Step | Random | New | Surprise | Progress |
|---|---|---|---|---|
| 100 | 52 | 52 | 52 | 52 |
| 250 | 99 | 117 | 106 | 100 |
| 500 | 146 | 188 | 169 | 145 |
| 750 | 169 | 192 | 186 | 167 |
| 1000 | 180 | 192 | 187 | 178 |
| 1500 | 189 | 192 | 187 | 188 |
| 2000 | 191 | 192 | 187 | 191 |
| 3000 | 192 | 192 | 187 | 192 |
| 5000 | 192 | 192 | 187 | 192 |
