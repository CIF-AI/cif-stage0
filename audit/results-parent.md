# A growing dot with a parent: results (1 January 2027)

Predictions were committed first, in 9d1a4e3 (`PREDICTIONS-PARENT.md`). 200 seeds, 20000-20199.
Rerun with `cargo run --release --example parent -- main`, `corrected` or `followup`.

## Verdicts

| ID | Predicted | As committed | Corrected worlds | Verdict |
|---|---|---|---|---|
| G1 (main) | Fading beats steady by 5+ alone | +3.0 ±1.7 | -0.1 ±1.6 | FAILED |
| G2 | Fading beats no parent by 10+ | -34.5 ±4.8 | -26.8 ±5.4 | FAILED, and reversed |
| G3 | Fading beats the same total of steady help by 3+ | 0.0 ±1.7 | +0.2 ±1.8 | FAILED |
| G4 | Steady at least as good while the parent is there | +43.1 ±1.5 | same | Held |
| G5 | Fixed taste: fading and steady within 3 alone | +2.5 ±1.7 | +0.3 ±1.6 | Held |
| G6 | Watchful no more than 3 below fading | +20.4 ±5.4 | +22.4 ±5.2 | Held |
| S1 | Touch first beats sight only by 10+ at step 500 | +17.3 | same | Held |
| S2 | Touch only ends age 1 10+ below touch first | 27.4 below | same | Held |
| S3 | Clear sight at birth no worse at the end of age 1 | 4.4 better | same | Held |
| A1 | Never-weakening memories cost 5+ at the end of age 2 | 11.2 | same | Held |

## A flaw in the committed worlds
In about one world in three, age 3's buttons mean the same as age 1's. A stuck child that
learned nothing in age 2 then scores well by luck. This flattered children without a
parent. It was found after the main run, while asking why parents did harm even when
taste was fixed. In the corrected worlds all three ages differ. No verdict changes, but
the fixed-taste difference disappears (+1.0 ±1.6), which is what shows it was luck.
Two earlier guesses at the cause (familiarity counts, outdated sights) were tested and
were wrong: see the follow-up.

## What it says
- With taste fixed, every child ends near 20% alone, whatever its parent did.
- So the only thing that outlasts the parent here is whether the child came to like the
  new. A parent who leads on a timetable makes the discoveries itself, and the child's own
  presses rarely teach it anything. Taste ends at +0.85 (fading) and +0.90 (steady),
  against +0.32 (none) and +0.39 (watchful).
- The watchful parent's child knew far more while it was there (79 against 48) and a little
  less afterwards (43.8 ±1.6 against 49.9 ±1.7 with 2,000 worlds). An earlier version of
  this file said there was no measurable harm. 200 worlds were too few to see it.
- If the child also learns habits from presses its parent chose, the picture shifts: fading
  then beats steady by 9.5 ±6.5, and watchful is best by far (80.2).
- Not predicted: a child with sight only, the weak sense, did worse early (52.8 against
  70.1) and ended at 100% alone. Being wrong more often kept its own presses teaching it
  things. With taste fixed that advantage is gone.

## Were 200 worlds enough?
Rerun on 2,000 fresh worlds (50000-51999) in the corrected setup: every verdict above
stands. Fading against steady is +1.2 ±0.5: real, but far under the 5 points predicted.
200 was enough to judge a 5-point claim between the parents, and not enough to compare
watchful with none, where children vary far more. Full table at the end.

## Limits
- One toy world. The rule for how taste changes is an assumption, and it drives the result.
  At habit rate 0.01 no parent makes a difference. At 0.1 and 0.3 the ordering is sharper,
  and there fading beats steady by 16 to 25 points, as first predicted.
- The corrected runs, the follow-up and the sight-only reading came after seeing results.
- Nothing here is advice about real babies, who can't be left to find out for themselves.

## As committed
| Run | Step 500 | End age 1 | End age 2 | End age 3 (alone) | Recent score | Taste (+1 familiar, -1 new) | % led |
|---|---|---|---|---|---|---|---|
| main: no parent | 67.6 | 82.1 | 46.9 | 57.0 ±4.7 | 100 | +0.32 | 0 |
| main: fading | 70.1 | 95.6 | 41.9 | 22.4 ±1.4 | 100 | +0.85 | 25 |
| main: steady | 70.2 | 98.5 | 85.1 | 19.5 ±1.1 | 100 | +0.90 | 50 |
| main: steady, same total help as fading | 69.0 | 93.8 | 56.7 | 22.4 ±1.4 | 100 | +0.76 | 25 |
| main: watchful | 67.7 | 92.9 | 79.1 | 42.8 ±4.9 | 99 | +0.39 | 16 |
| taste fixed for life: no parent | 67.5 | 69.1 | 20.1 | 33.7 ±2.7 | 100 | +1.00 | 0 |
| taste fixed for life: fading | 69.9 | 95.0 | 41.3 | 23.2 ±1.4 | 100 | +1.00 | 25 |
| taste fixed for life: steady | 70.2 | 98.1 | 85.0 | 20.7 ±1.1 | 100 | +1.00 | 50 |
| taste fixed for life: steady, same total help as fading | 69.0 | 92.5 | 56.9 | 22.1 ±1.2 | 100 | +1.00 | 25 |
| taste fixed for life: watchful | 67.4 | 90.5 | 73.5 | 22.2 ±1.2 | 100 | +1.00 | 23 |
| also learns habits from led presses: no parent | 67.6 | 82.1 | 46.9 | 57.0 ±4.7 | 100 | +0.32 | 0 |
| also learns habits from led presses: fading | 70.2 | 97.0 | 71.3 | 55.6 ±4.7 | 97 | +0.07 | 25 |
| also learns habits from led presses: steady | 70.1 | 98.9 | 92.4 | 46.2 ±4.5 | 98 | +0.11 | 50 |
| also learns habits from led presses: steady, same total help as fading | 69.0 | 96.0 | 94.2 | 56.4 ±4.5 | 97 | +0.02 | 25 |
| also learns habits from led presses: watchful | 67.7 | 94.1 | 91.1 | 79.4 ±3.9 | 98 | -0.14 | 6 |
| Stage 0 cooling: no parent | 66.5 | 63.3 | 20.4 | 33.4 ±2.7 | 100 | +0.94 | 0 |
| Stage 0 cooling: fading | 70.0 | 89.4 | 43.5 | 22.7 ±1.4 | 100 | +0.97 | 25 |
| Stage 0 cooling: steady | 70.0 | 96.1 | 86.2 | 20.2 ±1.1 | 100 | +0.97 | 50 |
| Stage 0 cooling: steady, same total help as fading | 68.7 | 85.0 | 62.0 | 21.1 ±1.0 | 100 | +0.96 | 25 |
| Stage 0 cooling: watchful | 66.7 | 85.8 | 80.8 | 20.7 ±1.1 | 100 | +0.94 | 26 |
| habit 0.01: no parent | 67.7 | 71.0 | 19.8 | 35.2 ±3.0 | 100 | +0.86 | 0 |
| habit 0.01: fading | 70.0 | 95.3 | 41.5 | 23.0 ±1.4 | 100 | +0.96 | 25 |
| habit 0.01: steady | 70.3 | 98.4 | 85.5 | 20.3 ±1.1 | 100 | +0.97 | 50 |
| habit 0.01: steady, same total help as fading | 69.2 | 92.6 | 54.4 | 23.1 ±1.3 | 100 | +0.93 | 25 |
| habit 0.01: watchful | 67.5 | 90.7 | 74.2 | 21.9 ±1.4 | 100 | +0.88 | 22 |
| habit 0.1: no parent | 67.9 | 94.9 | 88.7 | 93.6 ±2.7 | 100 | -0.57 | 0 |
| habit 0.1: fading | 70.1 | 97.1 | 60.5 | 43.2 ±4.6 | 99 | +0.38 | 25 |
| habit 0.1: steady | 70.0 | 98.8 | 88.7 | 25.6 ±2.9 | 100 | +0.62 | 50 |
| habit 0.1: steady, same total help as fading | 69.2 | 96.9 | 82.4 | 59.2 ±5.3 | 99 | +0.10 | 25 |
| habit 0.1: watchful | 68.0 | 96.6 | 93.1 | 89.1 ±3.8 | 100 | -0.51 | 4 |
| habit 0.3: no parent | 67.4 | 97.3 | 97.9 | 98.6 ±1.4 | 100 | -0.86 | 0 |
| habit 0.3: fading | 70.2 | 98.5 | 88.1 | 82.1 ±4.6 | 100 | -0.38 | 25 |
| habit 0.3: steady | 70.0 | 99.2 | 95.5 | 56.7 ±5.5 | 99 | +0.03 | 50 |
| habit 0.3: steady, same total help as fading | 69.1 | 98.3 | 94.8 | 88.6 ±3.7 | 100 | -0.55 | 25 |
| habit 0.3: watchful | 67.6 | 97.7 | 98.6 | 98.6 ±1.5 | 100 | -0.85 | 1 |
| senses: best first, sight grows (fading parent) | 70.1 | 95.6 | 41.9 | 22.4 ±1.4 | 100 | +0.85 | 25 |
| senses: touch only | 69.9 | 68.2 | 54.7 | 21.9 ±1.3 | 94 | +0.95 | 25 |
| senses: sight only | 52.8 | 99.1 | 99.7 | 100.0 ±0.0 | 100 | -0.61 | 25 |
| senses: clear sight at birth | 95.2 | 100.0 | 40.2 | 22.8 ±1.3 | 100 | +0.80 | 25 |
| old memories never weaken | 70.6 | 94.3 | 30.7 | 31.7 ±2.6 | 98 | +0.89 | 25 |

Paired differences in the exam, same worlds (points, 95% interval)

| Block | Fading - none, alone | Fading - steady, alone | Fading - same total steady, alone | Watchful - fading, alone | Steady - fading, end of age 2 |
|---|---|---|---|---|---|
| main | -34.5 ±4.8 | +3.0 ±1.7 | +0.0 ±1.7 | +20.4 ±5.4 | +43.1 ±1.5 |
| taste fixed for life | -10.5 ±2.6 | +2.5 ±1.7 | +1.2 ±1.5 | -1.0 ±1.7 | +43.7 ±1.5 |
| also learns habits from led presses | -1.4 ±6.8 | +9.4 ±6.4 | -0.8 ±6.2 | +23.8 ±6.1 | +21.1 ±3.6 |
| Stage 0 cooling | -10.6 ±2.4 | +2.5 ±1.6 | +1.6 ±1.6 | -2.0 ±1.7 | +42.8 ±1.5 |
| habit 0.01 | -12.2 ±2.9 | +2.7 ±1.7 | -0.1 ±1.8 | -1.1 ±2.0 | +44.0 ±1.5 |
| habit 0.1 | -50.5 ±4.9 | +17.6 ±4.9 | -16.0 ±6.5 | +45.9 ±5.3 | +28.2 ±3.9 |
| habit 0.3 | -16.5 ±4.6 | +25.3 ±6.2 | -6.5 ±5.7 | +16.5 ±4.9 | +7.4 ±3.0 |

## Corrected worlds
| Run | Step 500 | End age 1 | End age 2 | End age 3 (alone) | Recent score | Taste (+1 familiar, -1 new) | % led |
|---|---|---|---|---|---|---|---|
| main: no parent | 67.6 | 82.1 | 46.9 | 46.4 ±5.3 | 99 | +0.32 | 0 |
| main: fading | 70.1 | 95.6 | 41.9 | 19.6 ±1.2 | 100 | +0.85 | 25 |
| main: steady | 70.2 | 98.5 | 85.1 | 19.7 ±1.1 | 100 | +0.90 | 50 |
| main: steady, same total help as fading | 69.0 | 93.8 | 56.7 | 19.5 ±1.3 | 100 | +0.76 | 25 |
| main: watchful | 67.7 | 92.9 | 79.1 | 42.0 ±5.0 | 99 | +0.39 | 16 |
| taste fixed for life: no parent | 67.5 | 69.1 | 20.1 | 19.3 ±1.0 | 100 | +1.00 | 0 |
| taste fixed for life: fading | 69.9 | 95.0 | 41.3 | 20.3 ±1.2 | 100 | +1.00 | 25 |
| taste fixed for life: steady | 70.2 | 98.1 | 85.0 | 19.9 ±1.1 | 100 | +1.00 | 50 |
| taste fixed for life: steady, same total help as fading | 69.0 | 92.5 | 56.9 | 19.6 ±1.0 | 100 | +1.00 | 25 |
| taste fixed for life: watchful | 67.4 | 90.5 | 73.5 | 19.9 ±1.1 | 100 | +1.00 | 23 |
| also learns habits from led presses: no parent | 67.6 | 82.1 | 46.9 | 46.4 ±5.3 | 99 | +0.32 | 0 |
| also learns habits from led presses: fading | 70.2 | 97.0 | 71.3 | 54.7 ±4.7 | 97 | +0.07 | 25 |
| also learns habits from led presses: steady | 70.1 | 98.9 | 92.4 | 45.2 ±4.5 | 98 | +0.11 | 50 |
| also learns habits from led presses: steady, same total help as fading | 69.0 | 96.0 | 94.2 | 54.3 ±4.4 | 97 | +0.03 | 25 |
| also learns habits from led presses: watchful | 67.7 | 94.1 | 91.1 | 80.2 ±3.8 | 97 | -0.14 | 6 |
| Stage 0 cooling: no parent | 66.5 | 63.3 | 20.4 | 18.8 ±1.0 | 100 | +0.94 | 0 |
| Stage 0 cooling: fading | 70.0 | 89.4 | 43.5 | 19.3 ±1.1 | 100 | +0.97 | 25 |
| Stage 0 cooling: steady | 70.0 | 96.1 | 86.2 | 19.1 ±1.1 | 100 | +0.97 | 50 |
| Stage 0 cooling: steady, same total help as fading | 68.7 | 85.0 | 62.0 | 19.7 ±1.0 | 100 | +0.96 | 25 |
| Stage 0 cooling: watchful | 66.7 | 85.8 | 80.8 | 19.9 ±1.1 | 100 | +0.94 | 26 |
| habit 0.01: no parent | 67.7 | 71.0 | 19.8 | 18.9 ±1.3 | 100 | +0.86 | 0 |
| habit 0.01: fading | 70.0 | 95.3 | 41.5 | 20.3 ±1.3 | 100 | +0.96 | 25 |
| habit 0.01: steady | 70.3 | 98.4 | 85.5 | 19.1 ±1.1 | 100 | +0.97 | 50 |
| habit 0.01: steady, same total help as fading | 69.2 | 92.6 | 54.4 | 20.0 ±1.1 | 100 | +0.93 | 25 |
| habit 0.01: watchful | 67.5 | 90.7 | 74.2 | 20.4 ±1.4 | 100 | +0.88 | 22 |
| habit 0.1: no parent | 67.9 | 94.9 | 88.7 | 91.7 ±3.4 | 100 | -0.57 | 0 |
| habit 0.1: fading | 70.1 | 97.1 | 60.5 | 40.8 ±4.8 | 99 | +0.39 | 25 |
| habit 0.1: steady | 70.0 | 98.8 | 88.7 | 24.6 ±2.9 | 100 | +0.62 | 50 |
| habit 0.1: steady, same total help as fading | 69.2 | 96.9 | 82.4 | 58.6 ±5.4 | 99 | +0.10 | 25 |
| habit 0.1: watchful | 68.0 | 96.6 | 93.1 | 89.3 ±3.8 | 100 | -0.51 | 4 |
| habit 0.3: no parent | 67.4 | 97.3 | 97.9 | 98.3 ±1.7 | 100 | -0.86 | 0 |
| habit 0.3: fading | 70.2 | 98.5 | 88.1 | 81.1 ±4.7 | 100 | -0.37 | 25 |
| habit 0.3: steady | 70.0 | 99.2 | 95.5 | 56.5 ±5.5 | 99 | +0.03 | 50 |
| habit 0.3: steady, same total help as fading | 69.1 | 98.3 | 94.8 | 88.3 ±3.8 | 100 | -0.55 | 25 |
| habit 0.3: watchful | 67.6 | 97.7 | 98.6 | 98.7 ±1.4 | 100 | -0.84 | 1 |
| senses: best first, sight grows (fading parent) | 70.1 | 95.6 | 41.9 | 19.6 ±1.2 | 100 | +0.85 | 25 |
| senses: touch only | 69.9 | 68.2 | 54.7 | 19.3 ±1.2 | 92 | +0.95 | 25 |
| senses: sight only | 52.8 | 99.1 | 99.7 | 100.0 ±0.0 | 100 | -0.61 | 25 |
| senses: clear sight at birth | 95.2 | 100.0 | 40.2 | 19.7 ±1.1 | 100 | +0.80 | 25 |
| old memories never weaken | 70.6 | 94.3 | 30.7 | 17.1 ±1.0 | 97 | +0.89 | 25 |

Paired differences in the exam, same worlds (points, 95% interval)

| Block | Fading - none, alone | Fading - steady, alone | Fading - same total steady, alone | Watchful - fading, alone | Steady - fading, end of age 2 |
|---|---|---|---|---|---|
| main | -26.8 ±5.4 | -0.1 ±1.6 | +0.2 ±1.8 | +22.4 ±5.2 | +43.1 ±1.5 |
| taste fixed for life | +1.0 ±1.6 | +0.3 ±1.6 | +0.7 ±1.5 | -0.4 ±1.6 | +43.7 ±1.5 |
| also learns habits from led presses | +8.3 ±7.3 | +9.5 ±6.5 | +0.3 ±6.1 | +25.5 ±6.2 | +21.1 ±3.6 |
| Stage 0 cooling | +0.5 ±1.4 | +0.2 ±1.4 | -0.5 ±1.4 | +0.6 ±1.5 | +42.8 ±1.5 |
| habit 0.01 | +1.4 ±2.0 | +1.2 ±1.5 | +0.3 ±1.8 | +0.1 ±1.9 | +44.0 ±1.5 |
| habit 0.1 | -50.9 ±5.4 | +16.2 ±5.1 | -17.8 ±6.6 | +48.5 ±5.3 | +28.2 ±3.9 |
| habit 0.3 | -17.1 ±4.8 | +24.6 ±6.2 | -7.2 ±5.7 | +17.5 ±5.0 | +7.4 ±3.0 |

## Follow-up, original worlds
| Run | Step 500 | End age 1 | End age 2 | End age 3 (alone) | Recent score | Taste (+1 familiar, -1 new) | % led |
|---|---|---|---|---|---|---|---|
| habit 0.03, no parent, familiarity wiped when the parent leaves | 67.6 | 82.1 | 46.9 | 57.9 ±4.8 | 100 | +0.32 | 0 |
| habit 0.03, no parent, old sights wiped when the parent leaves | 67.6 | 82.1 | 46.9 | 59.5 ±4.8 | 100 | +0.32 | 0 |
| habit 0.03, fading, familiarity wiped when the parent leaves | 70.1 | 95.6 | 41.9 | 21.8 ±1.2 | 100 | +0.85 | 25 |
| habit 0.03, fading, old sights wiped when the parent leaves | 70.1 | 95.6 | 41.9 | 22.2 ±1.3 | 100 | +0.85 | 25 |
| habit 0.03, steady, familiarity wiped when the parent leaves | 70.2 | 98.5 | 85.1 | 20.0 ±1.1 | 100 | +0.90 | 50 |
| habit 0.03, steady, old sights wiped when the parent leaves | 70.2 | 98.5 | 85.1 | 19.7 ±1.1 | 100 | +0.90 | 50 |
| habit 0.03, watchful, familiarity wiped when the parent leaves | 67.7 | 92.9 | 79.1 | 43.2 ±5.0 | 100 | +0.39 | 16 |
| habit 0.03, watchful, old sights wiped when the parent leaves | 67.7 | 92.9 | 79.1 | 43.6 ±5.1 | 100 | +0.39 | 16 |
| taste fixed for life, no parent, familiarity wiped when the parent leaves | 67.5 | 69.1 | 20.1 | 33.9 ±2.7 | 100 | +1.00 | 0 |
| taste fixed for life, no parent, old sights wiped when the parent leaves | 67.5 | 69.1 | 20.1 | 34.4 ±2.7 | 100 | +1.00 | 0 |
| taste fixed for life, fading, familiarity wiped when the parent leaves | 69.9 | 95.0 | 41.3 | 23.9 ±1.4 | 100 | +1.00 | 25 |
| taste fixed for life, fading, old sights wiped when the parent leaves | 69.9 | 95.0 | 41.3 | 23.6 ±1.4 | 100 | +1.00 | 25 |
| taste fixed for life, steady, familiarity wiped when the parent leaves | 70.2 | 98.1 | 85.0 | 20.8 ±1.1 | 100 | +1.00 | 50 |
| taste fixed for life, steady, old sights wiped when the parent leaves | 70.2 | 98.1 | 85.0 | 21.0 ±1.2 | 100 | +1.00 | 50 |
| taste fixed for life, watchful, familiarity wiped when the parent leaves | 67.4 | 90.5 | 73.5 | 21.7 ±1.2 | 100 | +1.00 | 23 |
| taste fixed for life, watchful, old sights wiped when the parent leaves | 67.4 | 90.5 | 73.5 | 22.0 ±1.2 | 100 | +1.00 | 23 |
| sight only, no parent | 51.2 | 98.1 | 100.0 | 100.0 ±0.0 | 100 | -0.99 | 0 |
| sight only, taste fixed for life, no parent | 47.8 | 71.5 | 13.4 | 27.5 ±2.4 | 100 | +1.00 | 0 |
| sight only, steady | 52.5 | 99.4 | 100.0 | 98.6 ±1.1 | 99 | -0.44 | 50 |
| sight only, taste fixed for life, steady | 52.0 | 98.1 | 84.9 | 20.6 ±0.9 | 100 | +1.00 | 50 |

## Corrected worlds, 2,000 fresh worlds
| Run | Step 500 | End age 1 | End age 2 | End age 3 (alone) | Recent score | Taste (+1 familiar, -1 new) | % led |
|---|---|---|---|---|---|---|---|
| main: no parent | 67.3 | 83.5 | 48.4 | 49.9 ±1.7 | 99 | +0.29 | 0 |
| main: fading | 69.9 | 95.6 | 41.9 | 20.4 ±0.4 | 100 | +0.85 | 25 |
| main: steady | 70.0 | 98.4 | 85.3 | 19.3 ±0.3 | 100 | +0.90 | 50 |
| main: steady, same total help as fading | 69.0 | 93.9 | 56.7 | 20.5 ±0.5 | 100 | +0.75 | 25 |
| main: watchful | 67.4 | 92.9 | 79.3 | 43.8 ±1.6 | 100 | +0.37 | 15 |
| taste fixed for life: no parent | 67.3 | 70.6 | 19.5 | 19.7 ±0.4 | 100 | +1.00 | 0 |
| taste fixed for life: fading | 69.9 | 95.1 | 41.7 | 19.7 ±0.3 | 100 | +1.00 | 25 |
| taste fixed for life: steady | 70.0 | 98.3 | 84.9 | 19.2 ±0.3 | 100 | +1.00 | 50 |
| taste fixed for life: steady, same total help as fading | 69.0 | 92.4 | 55.4 | 19.7 ±0.3 | 100 | +1.00 | 25 |
| taste fixed for life: watchful | 67.5 | 90.1 | 74.0 | 19.8 ±0.3 | 100 | +1.00 | 23 |
| also learns habits from led presses: no parent | 67.3 | 83.5 | 48.4 | 49.9 ±1.7 | 99 | +0.29 | 0 |
| also learns habits from led presses: fading | 69.9 | 97.0 | 74.1 | 57.3 ±1.4 | 96 | +0.07 | 25 |
| also learns habits from led presses: steady | 70.0 | 98.8 | 92.6 | 45.1 ±1.4 | 98 | +0.11 | 50 |
| also learns habits from led presses: steady, same total help as fading | 68.9 | 96.3 | 94.1 | 57.7 ±1.4 | 97 | +0.02 | 25 |
| also learns habits from led presses: watchful | 67.4 | 94.7 | 90.8 | 79.5 ±1.3 | 97 | -0.16 | 6 |
| Stage 0 cooling: no parent | 66.2 | 63.2 | 19.3 | 20.1 ±0.4 | 100 | +0.94 | 0 |
| Stage 0 cooling: fading | 69.7 | 89.3 | 43.8 | 20.3 ±0.4 | 100 | +0.97 | 25 |
| Stage 0 cooling: steady | 69.9 | 96.1 | 86.5 | 19.1 ±0.3 | 100 | +0.97 | 50 |
| Stage 0 cooling: steady, same total help as fading | 68.3 | 84.6 | 61.7 | 19.9 ±0.4 | 100 | +0.96 | 25 |
| Stage 0 cooling: watchful | 66.7 | 86.1 | 80.5 | 19.9 ±0.4 | 100 | +0.94 | 26 |
| habit 0.01: no parent | 67.3 | 71.7 | 19.9 | 19.5 ±0.4 | 100 | +0.86 | 0 |
| habit 0.01: fading | 69.9 | 95.2 | 41.5 | 20.1 ±0.4 | 100 | +0.95 | 25 |
| habit 0.01: steady | 70.0 | 98.3 | 85.1 | 19.0 ±0.3 | 100 | +0.97 | 50 |
| habit 0.01: steady, same total help as fading | 69.0 | 92.8 | 56.0 | 19.8 ±0.3 | 100 | +0.93 | 25 |
| habit 0.01: watchful | 67.4 | 90.4 | 73.7 | 19.9 ±0.4 | 100 | +0.87 | 23 |
| habit 0.1: no parent | 67.3 | 95.2 | 88.8 | 91.7 ±1.1 | 100 | -0.58 | 0 |
| habit 0.1: fading | 69.9 | 97.2 | 61.3 | 40.7 ±1.5 | 99 | +0.38 | 25 |
| habit 0.1: steady | 70.0 | 98.8 | 89.1 | 24.7 ±0.9 | 100 | +0.61 | 50 |
| habit 0.1: steady, same total help as fading | 68.9 | 97.1 | 82.5 | 58.9 ±1.7 | 99 | +0.07 | 25 |
| habit 0.1: watchful | 67.5 | 96.6 | 93.6 | 88.9 ±1.2 | 100 | -0.52 | 4 |
| habit 0.3: no parent | 67.5 | 97.1 | 97.0 | 97.7 ±0.6 | 100 | -0.85 | 0 |
| habit 0.3: fading | 70.0 | 98.5 | 87.3 | 80.0 ±1.5 | 100 | -0.37 | 25 |
| habit 0.3: steady | 70.0 | 99.2 | 95.5 | 62.4 ±1.7 | 99 | -0.06 | 50 |
| habit 0.3: steady, same total help as fading | 69.0 | 98.4 | 95.8 | 89.5 ±1.1 | 99 | -0.57 | 25 |
| habit 0.3: watchful | 67.6 | 97.5 | 98.5 | 98.0 ±0.5 | 100 | -0.85 | 2 |
| senses: best first, sight grows (fading parent) | 69.9 | 95.6 | 41.9 | 20.4 ±0.4 | 100 | +0.85 | 25 |
| senses: touch only | 69.7 | 67.3 | 54.3 | 20.7 ±0.4 | 93 | +0.95 | 25 |
| senses: sight only | 52.5 | 99.0 | 99.7 | 100.0 ±0.0 | 100 | -0.60 | 25 |
| senses: clear sight at birth | 95.2 | 100.0 | 40.2 | 19.5 ±0.4 | 100 | +0.80 | 25 |
| old memories never weaken | 70.4 | 94.3 | 30.6 | 17.2 ±0.3 | 99 | +0.89 | 25 |

Paired differences in the exam, same worlds (points, 95% interval)

| Block | Fading - none, alone | Fading - steady, alone | Fading - same total steady, alone | Watchful - fading, alone | Steady - fading, end of age 2 |
|---|---|---|---|---|---|
| main | -29.4 ±1.8 | +1.2 ±0.5 | -0.1 ±0.6 | +23.3 ±1.6 | +43.4 ±0.5 |
| taste fixed for life | -0.0 ±0.5 | +0.4 ±0.5 | -0.0 ±0.5 | +0.1 ±0.5 | +43.2 ±0.5 |
| also learns habits from led presses | +7.5 ±2.1 | +12.2 ±1.9 | -0.3 ±1.9 | +22.2 ±1.8 | +18.4 ±1.1 |
| Stage 0 cooling | +0.2 ±0.5 | +1.2 ±0.5 | +0.4 ±0.5 | -0.5 ±0.5 | +42.7 ±0.5 |
| habit 0.01 | +0.6 ±0.5 | +1.1 ±0.5 | +0.3 ±0.5 | -0.2 ±0.5 | +43.6 ±0.5 |
| habit 0.1 | -51.0 ±1.7 | +16.0 ±1.6 | -18.2 ±2.0 | +48.2 ±1.8 | +27.8 ±1.2 |
| habit 0.3 | -17.7 ±1.6 | +17.6 ±2.1 | -9.6 ±1.8 | +18.0 ±1.6 | +8.2 ±1.0 |
