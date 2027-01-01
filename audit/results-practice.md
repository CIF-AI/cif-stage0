# A world where skills take practice: results (1 January 2027)

Predictions were committed first, in c21acc7 (`PREDICTIONS-PRACTICE.md`). 1,000 worlds.
Rerun with `cargo run --release --example practice`.

| ID | Predicted | Result at step 5,000 | Verdict |
|---|---|---|---|
| B1 | Getting better beats random, least tried and surprise | Beat surprise by 34.7 points, lost to random by 3.8 and to least tried by 4.3 | Failed |
| B2 | Changing mindset helps | To surprise: +9.2 ±0.4 points. To random: +0.3 ±0.4, no clear difference | Held |
| C1 | Plain getting better neglects slow starters by 10 or more points | 21.7% against 99.9% for steady skills | Held |
| C2 | Mindset to random beats mindset to surprise | The opposite, by 9.0 points | Failed |
| C3 | Surprise comes last of the four plain dots | 39.2%, far behind | Held |

B1 and B2 are Barak's. C1 to C3 are Claude's. The mindset-changing dot is Barak's design.

## What it says
- Getting better led random and least tried from about step 1,000 to step 4,000. It mastered
  the steady skills, then lost the lead because it had neglected the slow starters. With
  nothing to show for the first 200 tries, a slow starter looks the same as an impossible one.
- Surprise was the worst dot on its own and the best one to switch to. Alone, it spent 82%
  of its time on the impossible. In short spells it went to things it was still bad at,
  which included the slow starters, and then getting better took over.
- Mindset to random did little. A likely reason is that getting better already goes random
  when nothing is improving. Not tested.

## Follow-up, written after seeing those results
Is it noticing the plateau that helps, or would any regular dose of surprise do? Fresh
seeds, 95000-95999, with a dot that switches on a fixed timer. Rerun with
`cargo run --release --example practice -- 1000 after`.
- **Mostly the dose.** In the same world the plateau dot beat the timer by 0.3 ±0.4 points
  with 50-step spells (no clear difference) and 1.1 ±0.5 with 200-step spells.
- With no slow starters the plateau dot did better than the timer, by 1.3 and 3.2 points.
  With nothing impossible the timer did better, by 2.7 and 2.4. The two did not always spend
  the same share of time on surprise, so part of those gaps may be dose.
- The 50-step plateau dot beat least tried in all four worlds, by 4.2 to 9.3 points.
- With no slow starters, plain getting better was best (96.7%). Changing mindset cost it
  about 2 points. So changing mindset pays when some skills hide their progress at first.

## Limits
- The world was designed to give getting better a fair chance, and slow starters are what
  make changing mindset worth it. Real skills may not come in these four kinds.
- The 5-point trigger and the 50-step spell were chosen before the run, not tuned. The
  10-point trigger and 200-step spells gave the same order.
- No forgetting, and the steps stop at 5,000. The order of the dots depends on when you look.

## Full results
| Dot | Average skill at 5,000 % | Easy | Steady | Slow start | Time in the impossible % | Time in other mindset % |
|---|---|---|---|---|---|---|
| random | 77.7 ±0.2 | 100.0 | 77.5 ±0.4 | 55.5 ±0.8 | 24.9 | 0.0 |
| least tried | 78.1 ±0.0 | 100.0 | 78.1 ±0.0 | 56.3 ±0.0 | 25.0 | 0.0 |
| surprise | 39.2 ±0.1 | 98.7 | 12.3 ±0.2 | 6.5 ±0.3 | 82.3 | 0.0 |
| getting better | 73.9 ±0.3 | 100.0 | 99.9 ±0.1 | 21.7 ±0.8 | 14.7 | 0.0 |
| mindset to random | 74.1 ±0.3 | 100.0 | 99.7 ±0.1 | 22.7 ±0.9 | 15.1 | 21.5 |
| mindset to surprise | 83.1 ±0.3 | 100.0 | 97.2 ±0.3 | 52.1 ±1.0 | 18.5 | 19.6 |
| mindset to least tried | 78.7 ±0.2 | 100.0 | 99.3 ±0.1 | 36.8 ±0.7 | 17.3 | 20.5 |
| mindset to random, 200 steps | 74.3 ±0.3 | 100.0 | 99.1 ±0.2 | 23.6 ±0.9 | 15.7 | 44.5 |
| mindset to surprise, 200 steps | 84.9 ±0.4 | 100.0 | 82.1 ±0.7 | 72.8 ±1.2 | 26.9 | 39.9 |
| mindset to random, 10-point trigger | 74.5 ±0.3 | 100.0 | 99.7 ±0.1 | 24.0 ±0.9 | 15.4 | 27.7 |
| mindset to surprise, 10-point trigger | 85.5 ±0.3 | 100.0 | 94.2 ±0.4 | 62.4 ±1.1 | 20.3 | 25.9 |

Paired differences at step 5,000, in points

- getting better minus random: -3.80 ±0.35
- getting better minus least tried: -4.26 ±0.28
- getting better minus surprise: +34.71 ±0.32
- mindset to random minus getting better: +0.26 ±0.37
- mindset to surprise minus getting better: +9.21 ±0.39
- mindset to random minus mindset to surprise: -8.95 ±0.41
- random minus surprise: +38.50 ±0.28
- least tried minus surprise: +38.96 ±0.15
- mindset to random minus least tried: -3.99 ±0.28
- mindset to surprise minus least tried: +4.96 ±0.32
- mindset to least tried minus least tried: +0.58 ±0.20

Average skill over time, %

| Step | Random | Least tried | Surprise | Getting better | To random | To surprise |
|---|---|---|---|---|---|---|
| 100 | 19.3 | 19.3 | 19.3 | 19.3 | 19.3 | 19.3 |
| 500 | 34.9 | 35.9 | 35.0 | 34.6 | 34.7 | 34.7 |
| 1000 | 38.5 | 38.5 | 37.1 | 39.4 | 39.4 | 39.3 |
| 1500 | 41.2 | 41.1 | 38.1 | 46.5 | 46.2 | 45.7 |
| 2000 | 43.9 | 43.7 | 38.8 | 52.9 | 52.4 | 51.2 |
| 2500 | 47.0 | 46.4 | 39.0 | 58.3 | 57.7 | 56.3 |
| 3000 | 51.1 | 49.0 | 39.0 | 62.6 | 61.9 | 60.7 |
| 3500 | 56.6 | 54.7 | 39.0 | 65.3 | 65.0 | 65.3 |
| 4000 | 63.3 | 62.5 | 39.1 | 67.0 | 66.9 | 70.5 |
| 4500 | 70.5 | 70.3 | 39.1 | 69.3 | 69.6 | 76.6 |
| 5000 | 77.7 | 78.1 | 39.2 | 73.9 | 74.1 | 83.1 |

## Full follow-up

### Same world [4, 4, 4, 4]

| Dot | Average skill at 2,500 % | At 5,000 % | Time in other mindset % |
|---|---|---|---|
| random | 47.1 ±0.1 | 77.5 ±0.2 | 0.0 |
| least tried | 46.4 ±0.0 | 78.1 ±0.0 | 0.0 |
| getting better | 58.3 ±0.2 | 73.9 ±0.3 | 0.0 |
| surprise on a plateau, 50 steps | 56.4 ±0.2 | 83.3 ±0.3 | 19.5 |
| surprise on a timer, 50 steps | 55.8 ±0.2 | 83.0 ±0.4 | 19.6 |
| surprise on a plateau, 200 steps | 54.7 ±0.3 | 84.7 ±0.4 | 40.0 |
| surprise on a timer, 200 steps | 53.4 ±0.2 | 83.6 ±0.4 | 39.8 |

Plateau minus timer: +0.3 ±0.4 (50 steps), +1.1 ±0.5 (200 steps). Plateau, 50 steps, minus least tried: +5.2 ±0.3.

### No slow starters [4, 8, 0, 4]

| Dot | Average skill at 2,500 % | At 5,000 % | Time in other mindset % |
|---|---|---|---|
| random | 59.4 ±0.1 | 85.0 ±0.2 | 0.0 |
| least tried | 59.4 ±0.0 | 85.4 ±0.0 | 0.0 |
| getting better | 68.2 ±0.1 | 96.7 ±0.2 | 0.0 |
| surprise on a plateau, 50 steps | 67.6 ±0.2 | 94.8 ±0.2 | 14.2 |
| surprise on a timer, 50 steps | 65.9 ±0.1 | 93.5 ±0.2 | 19.6 |
| surprise on a plateau, 200 steps | 64.2 ±0.3 | 86.9 ±0.3 | 34.6 |
| surprise on a timer, 200 steps | 59.5 ±0.2 | 83.6 ±0.2 | 39.8 |

Plateau minus timer: +1.3 ±0.2 (50 steps), +3.2 ±0.3 (200 steps). Plateau, 50 steps, minus least tried: +9.3 ±0.2.

### Nothing impossible [6, 5, 5, 0]

| Dot | Average skill at 2,500 % | At 5,000 % | Time in other mindset % |
|---|---|---|---|
| random | 50.3 ±0.1 | 79.1 ±0.2 | 0.0 |
| least tried | 49.7 ±0.0 | 79.5 ±0.0 | 0.0 |
| getting better | 57.6 ±0.1 | 71.0 ±0.2 | 0.0 |
| surprise on a plateau, 50 steps | 56.9 ±0.1 | 83.7 ±0.2 | 15.8 |
| surprise on a timer, 50 steps | 56.9 ±0.2 | 86.4 ±0.2 | 19.6 |
| surprise on a plateau, 200 steps | 58.6 ±0.2 | 92.9 ±0.2 | 32.0 |
| surprise on a timer, 200 steps | 59.2 ±0.2 | 95.3 ±0.2 | 39.8 |

Plateau minus timer: -2.7 ±0.3 (50 steps), -2.4 ±0.2 (200 steps). Plateau, 50 steps, minus least tried: +4.2 ±0.2.

### Half impossible [2, 3, 3, 8]

| Dot | Average skill at 2,500 % | At 5,000 % | Time in other mindset % |
|---|---|---|---|
| random | 40.3 ±0.2 | 74.8 ±0.3 | 0.0 |
| least tried | 39.6 ±0.0 | 75.4 ±0.0 | 0.0 |
| getting better | 57.3 ±0.2 | 79.1 ±0.5 | 0.0 |
| surprise on a plateau, 50 steps | 54.2 ±0.3 | 84.5 ±0.5 | 23.2 |
| surprise on a timer, 50 steps | 54.0 ±0.3 | 84.0 ±0.5 | 19.6 |
| surprise on a plateau, 200 steps | 49.1 ±0.4 | 84.1 ±0.5 | 47.0 |
| surprise on a timer, 200 steps | 49.4 ±0.3 | 82.9 ±0.5 | 39.8 |

Plateau minus timer: +0.5 ±0.5 (50 steps), +1.2 ±0.6 (200 steps). Plateau, 50 steps, minus least tried: +9.2 ±0.5.
