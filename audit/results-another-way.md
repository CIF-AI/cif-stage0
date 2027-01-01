# Finding another way: results (1 January 2027)

Predictions were committed first, in 020cb9d (`PREDICTIONS-ANOTHER-WAY.md`). 1,000 worlds.
Rerun with `cargo run --release --example another_way`, and add `-- 1000 after` for the follow-up.
The idea came from an expert in newborn care: when something takes longer than expected, she
finds another way to help the child over the obstacle.

| ID | Predicted | Result | Verdict |
|---|---|---|---|
| B1 | Waiting too long means more steps to reach 50% skill than with her | 37 ±26 steps FEWER | Failed |
| B2 | Waiting too long does no more harm than impatience | 99.9% against 22.1% at step 20,000 | Held, but see below |
| B3 | It is mostly a delay | 0.1 points behind her by step 20,000 | Held |
| C1 | The child with her does best at step 8,000 | 94.0%, next best 79.3% | Held |
| C2 | Knowing which skills are slow is worth 3 points or more | 26.7 points | Held, but see below |
| C3 | Changing way alone, as soon as nothing shows, is worse on slow skills than never changing | 0.0% against 57.2% | Held |

B1 to B3 are Claude's reading of Barak's prediction. C1 to C3 are Claude's.

## What the follow-up changed
Written after seeing those results, on fresh seeds (105000-105999).
- **B1 failed because of where we put the finish line.** The delay comes later, on the hard
  cases. The typical child took 11,500 steps to reach 90% with the parent who waits too long
  and 7,300 with her. Barak's "it would take longer" is right about the whole journey.
- **Impatience only does lasting harm if leaving a way costs practice.** We had assumed half
  is lost. If all of it is kept, the impatient parent does as well as the one who waits too
  long (80.3% and 79.4% at step 8,000) and the child gets there (100.0% by 20,000). If all
  of it is lost, the child never learns anything. Our assumption decided that result.
- **Waiting too long cost the same whatever was lost.** About 79% at 8,000 and 99.9% at 20,000.
- **Her experience is worth less than C2 suggests.** We had picked 130 tries as the same patience for
  everything. 225 tries for everything does much better, 90.5% against her 94.2%. So knowing
  which skills are slow added about 4 points over the best single patience of the four we tried.
- Her rule of 1.5 times the usual was the best or close to it while at least half the practice was
  kept. When all of it is lost, 2 times the usual was clearly better (92.8% against 73.6%).

## What it says
- If you can't tell whether to wait or change, waiting a bit too long is the safer mistake
  in this world. It costs time. Changing too soon can cost everything.
- Trying another way is safest when it builds on what came before.

## Limits
- At least one of the three ways always works, and there is nothing impossible. Where a skill
  can't be learned, waiting would cost more.
- Every child has the same typical times, give or take 30%, and she knows them.
- There are no feelings here. Barak asked whether waiting might discourage a child. A child
  who gives up after long failure could make waiting too long much worse. Not tested.
- This is a model with a dot in it, not advice about children.

## Full results
| Child | Average skill at 8,000 % | Quick | Slow | At 20,000 % | Steps to 50% skill (never counts as 20,000) | Never reached 50% | Changes of way by 8,000 |
|---|---|---|---|---|---|---|---|
| alone, never changes | 57.2 ±0.8 | 57.1 ±1.1 | 57.2 ±1.0 | 57.2 ±0.8 | 6998 ±408 | 20.2% | 0 |
| alone, tries another way | 49.8 ±0.0 | 99.7 ±0.1 | 0.0 ±0.0 | 50.0 ±0.0 | 5208 ±84 | 0.0% | 267 |
| with her | 94.0 ±0.4 | 100.0 ±0.0 | 88.1 ±0.8 | 100.0 ±0.0 | 3164 ±18 | 0.0% | 29 |
| impatient parent | 5.5 ±0.2 | 10.0 ±0.4 | 1.0 ±0.1 | 22.1 ±0.6 | 19998 ±3 | 99.8% | 446 |
| waits too long | 79.3 ±0.5 | 100.0 ±0.0 | 58.6 ±1.1 | 99.9 ±0.1 | 3127 ±29 | 0.0% | 5 |
| timer | 54.5 ±0.1 | 100.0 ±0.0 | 9.1 ±0.2 | 68.0 ±0.2 | 4137 ±57 | 0.0% | 46 |
| same patience for everything | 67.3 ±0.4 | 99.9 ±0.1 | 34.7 ±0.8 | 100.0 ±0.0 | 4729 ±61 | 0.0% | 31 |

Paired differences

- B1, steps to 50%, waits too long minus with her: -36.6 ±26.2
- B2, skill at 20,000, waits too long minus impatient: +77.8 ±0.6
- B3, skill at 20,000, waits too long minus with her: -0.1 ±0.1
- C1/C2, skill at 8,000, with her minus alone, never changes: +36.9 ±0.7
- C1/C2, skill at 8,000, with her minus alone, tries another way: +44.2 ±0.4
- C1/C2, skill at 8,000, with her minus impatient parent: +88.5 ±0.4
- C1/C2, skill at 8,000, with her minus waits too long: +14.7 ±0.5
- C1/C2, skill at 8,000, with her minus timer: +39.5 ±0.4
- C1/C2, skill at 8,000, with her minus same patience for everything: +26.7 ±0.4
- C3, slow skills at 8,000, tries another way minus never changes: -57.2 ±1.0

Average skill over time, %

| Step | Never | Another way | With her | Impatient | Too long | Timer | Same patience |
|---|---|---|---|---|---|---|---|
| 500 | 9.7 | 1.4 | 6.1 | 0.0 | 9.7 | 9.7 | 9.7 |
| 1000 | 20.5 | 5.6 | 14.2 | 0.4 | 20.6 | 20.6 | 20.5 |
| 2000 | 29.8 | 21.5 | 30.7 | 1.7 | 32.2 | 31.0 | 29.4 |
| 3000 | 39.0 | 35.3 | 47.8 | 2.8 | 46.8 | 39.9 | 36.7 |
| 4000 | 48.9 | 43.8 | 63.3 | 3.5 | 62.0 | 46.1 | 43.8 |
| 6000 | 56.9 | 49.1 | 81.2 | 4.4 | 77.8 | 51.2 | 53.6 |
| 8000 | 57.2 | 49.8 | 94.0 | 5.5 | 79.3 | 54.5 | 67.3 |
| 10000 | 57.2 | 50.0 | 99.1 | 7.5 | 84.3 | 58.2 | 82.3 |
| 12000 | 57.2 | 50.0 | 99.8 | 10.1 | 90.7 | 61.4 | 93.5 |
| 16000 | 57.2 | 50.0 | 100.0 | 16.6 | 97.5 | 65.8 | 99.9 |
| 20000 | 57.2 | 50.0 | 100.0 | 22.1 | 99.9 | 68.0 | 100.0 |

## Full follow-up

### Practice kept when leaving a way: 100%

| Changes way after no sign for | Average skill at 8,000 % | At 20,000 % | Steps to 50% | Steps to 90% |
|---|---|---|---|---|
| 0.5 times the usual | 80.3 ±0.4 | 100.0 ±0.0 | 3100 | 9000 |
| 0.8 times the usual | 81.5 ±0.4 | 100.0 ±0.0 | 3100 | 8900 |
| 1 times the usual | 79.3 ±0.4 | 100.0 ±0.0 | 3000 | 9300 |
| 1.25 times the usual | 87.5 ±0.5 | 100.0 ±0.0 | 3000 | 8500 |
| 1.5 times the usual | 94.7 ±0.3 | 100.0 ±0.0 | 3000 | 7100 |
| 2 times the usual | 93.2 ±0.4 | 100.0 ±0.0 | 2700 | 7400 |
| 3 times the usual | 86.6 ±0.6 | 100.0 ±0.0 | 2800 | 8700 |
| 5 times the usual | 79.4 ±0.6 | 99.9 ±0.1 | 3100 | 11500 |
| 60 tries for everything | 81.5 ±0.4 | 100.0 ±0.0 | 3100 | 8900 |
| 130 tries for everything | 78.9 ±0.4 | 100.0 ±0.0 | 4600 | 9200 |
| 225 tries for everything | 90.6 ±0.5 | 100.0 ±0.0 | 3800 | 8000 |
| 400 tries for everything | 74.4 ±0.8 | 100.0 ±0.0 | 3900 | 10300 |

### Practice kept when leaving a way: 50%

| Changes way after no sign for | Average skill at 8,000 % | At 20,000 % | Steps to 50% | Steps to 90% |
|---|---|---|---|---|
| 0.5 times the usual | 5.6 ±0.2 | 21.7 ±0.5 | not by 20,000 | not by 20,000 |
| 0.8 times the usual | 51.7 ±0.5 | 97.0 ±0.3 | 7800 | 14600 |
| 1 times the usual | 69.2 ±0.4 | 100.0 ±0.0 | 4300 | 10800 |
| 1.25 times the usual | 84.6 ±0.5 | 100.0 ±0.0 | 3300 | 9100 |
| 1.5 times the usual | 94.2 ±0.4 | 100.0 ±0.0 | 3200 | 7300 |
| 2 times the usual | 92.9 ±0.4 | 100.0 ±0.0 | 2700 | 7400 |
| 3 times the usual | 86.6 ±0.6 | 100.0 ±0.0 | 2800 | 8700 |
| 5 times the usual | 79.4 ±0.6 | 99.9 ±0.1 | 3100 | 11500 |
| 60 tries for everything | 50.0 ±0.0 | 50.7 ±0.1 | 3100 | not by 20,000 |
| 130 tries for everything | 67.3 ±0.4 | 100.0 ±0.0 | 4700 | 11300 |
| 225 tries for everything | 90.5 ±0.5 | 100.0 ±0.0 | 3800 | 8000 |
| 400 tries for everything | 74.4 ±0.8 | 100.0 ±0.0 | 3900 | 10300 |

### Practice kept when leaving a way: 0%

| Changes way after no sign for | Average skill at 8,000 % | At 20,000 % | Steps to 50% | Steps to 90% |
|---|---|---|---|---|
| 0.5 times the usual | 0.0 ±0.0 | 0.0 ±0.0 | not by 20,000 | not by 20,000 |
| 0.8 times the usual | 1.0 ±0.0 | 1.1 ±0.1 | not by 20,000 | not by 20,000 |
| 1 times the usual | 14.5 ±0.4 | 20.1 ±0.5 | not by 20,000 | not by 20,000 |
| 1.25 times the usual | 43.5 ±0.6 | 60.0 ±0.6 | 10100 | not by 20,000 |
| 1.5 times the usual | 73.6 ±0.7 | 91.2 ±0.4 | 4400 | 18800 |
| 2 times the usual | 92.8 ±0.4 | 100.0 ±0.0 | 2700 | 7500 |
| 3 times the usual | 86.6 ±0.6 | 100.0 ±0.0 | 2800 | 8700 |
| 5 times the usual | 79.4 ±0.6 | 99.9 ±0.1 | 3100 | 11500 |
| 60 tries for everything | 50.0 ±0.0 | 50.0 ±0.0 | 3100 | not by 20,000 |
| 130 tries for everything | 52.4 ±0.1 | 53.8 ±0.2 | 4800 | not by 20,000 |
| 225 tries for everything | 90.4 ±0.5 | 99.9 ±0.0 | 3800 | 8000 |
| 400 tries for everything | 74.4 ±0.8 | 100.0 ±0.0 | 3900 | 10300 |

Steps are the median world.
