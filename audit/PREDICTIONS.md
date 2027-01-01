# Predictions, written before the runs (1 January 2027)

Code base: commit 1d2b19d. 40 new seeds (5000-5039), not used in the first audit.
Main measure: the EXAM. Ask the program about every situation on the board
(every square x every button) and count correct answers. It replaces the
rolling score, which could freeze.

"Matters" = removing it changes the mean exam score by more than 5 points.

Already seen in the first audit with other seeds, so these are replications,
not blind predictions: P5a, P5c, D3.

## Is each of the five abilities needed?
| ID | Remove | Prediction | Proved wrong if |
|---|---|---|---|
| P1a | Telling squares apart | Exam collapses below 20% | 20% or more |
| P1b | "Nearest match" guessing only | No change | Changes by more than 5 points |
| P2a | Signal/noise prior as written | Cannot be tested: it exists only in comments | Code for it is found |
| P2b | Stand-in: majority vote (use latest outcome instead), 20% noise | Exam drops by more than 5 points | Drop is 5 or less |
| P3a | self_caused tag as written | No change: it is never read | Code that reads it is found |
| P3b | Stand-in: ignoring the other dot, random other dot | Exam drops by more than 5 points at step 1000 | Drop is 5 or less |
| P4 | Storing experience | Exam is 0. True by definition, so weak evidence | Above 0 |
| P5a | Predictability-seeking (no preference) | Exam RISES by more than 5 points | Rise is 5 or less |

Claim under test: "these five are needed". It fails if any one can be removed
without loss.

## The discovery: seeking only the predictable stops learning
| ID | Test | Prediction | Proved wrong if |
|---|---|---|---|
| D1 | Keep the preference, never cool the randomness | Exam above 95%: preference AND cooling together do the damage | 95% or less |
| D2 | 20% and 50% noise | Noise does not rescue it: exam stays below 90% | 90% or more |
| D3 | Full curiosity, same cooling | Exam above 95% | 95% or less |
| D4 | Vary preference from seeking to curious in steps | Exam rises steadily, no step down over 3 points | Any such step down |
| D5 | Recent score minus exam score | Gap above 15 points for seekers, under 5 for curious | Either fails |
| D6 | 8x8 board | Gap is larger than on 5x5 | Same or smaller |
