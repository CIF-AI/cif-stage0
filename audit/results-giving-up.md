# A child who can give up: results (1 January 2027)

Predictions were committed first, in a977001 (`PREDICTIONS-GIVING-UP.md`). 1,000 worlds.
Rerun with `cargo run --release --example giving_up`, and add `-- 1000 after` for the follow-up.

Barak's prediction: "Then it's the end. You have to make sure the child doesn't give up."

| ID | Predicted | Result at step 20,000 | Verdict |
|---|---|---|---|
| B1 | Giving up is the end: under 10% of dropped skills are ever mastered | 0.0% | Held |
| B2 | Small wins before the child gives up beat none | +22.7 ±0.5 points (99.8% against 77.2%) | Held |
| B3 | Stepping in before beats stepping in after | +20.3 ±0.6 points | Held |
| C1 | Discouragement costs the child who is made to wait too long 20 points or more | 21.5 points | Held |
| C2 | The impatient parent's child still ends lowest without small wins | 4.1% against 78.4% | Held |
| C3 | Stepping in after wins back at least half of what before does | 2.3 of 22.7 points | Failed |

B1 to B3 are Claude's reading of Barak. C1 to C3 are Claude's.

## What it says
- Giving up was not programmed to be the end. The child could always try again, just rarely.
  It turned out to be the end because trying less means succeeding less, and success is what
  brings confidence back.
- Good timing alone stopped being enough. Without small wins, the child with her ended level
  with the one made to wait too long (77.2% and 78.4%). When the child couldn't be
  discouraged, both ended near 100%.
- Small wins are cheap: 132 of 20,000 steps, under 1%.

## Follow-up: how early is early enough?
Written after seeing those results, on fresh seeds (115000-115999). The "after" parent gave
only about 4 small wins, because most of the lost skills never reached the 5% mark. The child
had drifted away from them without fully stopping.
- Stepping in under 5% confidence gave 79.6%. Under 10% gave 87.3%, under 20% gave 97.1%,
  and under 50% gave 99.9%. So it need not be at the first wobble.
- A parent who goes to the dropped skill, wherever the child is, did no better. What mattered
  was when.

## Did the assumptions decide it?
- B2 and B3 held in all four other settings. Before beat none by 8.8 to 35.3 points and beat
  after by 8.8 to 23.7.
- B1 did not always hold. When each failure cost 2%, 16.9% of dropped skills were still
  mastered with no help, and 43.7% with help afterwards. So "the end" is too strong there.
- Small wins did not rescue the impatient parent's child (8.8%) unless all practice was kept
  when changing way (100.0%). Confidence can't replace a method that gets time to work.

## Limits
- Confidence here is one number for each skill, and a small win always works. That a success
  restores far more than a failure takes is our assumption.
- Small wins that are empty praise are not modelled. Here they are real successes.
- This is a model with a dot in it, not advice about children.

## Full results

### Main

| Child | Skill at 8,000 % | At 20,000 % | Quick | Slow | Small wins given | Skills it all but stopped trying, of 16 | Of those, mastered in the end % |
|---|---|---|---|---|---|---|---|
| with her, can't be discouraged | 94.2 ±0.4 | 100.0 ±0.0 | 100.0 | 100.0 | 0 | 0.0 | none stopped |
| impatient, can't be discouraged | 5.4 ±0.2 | 21.5 ±0.5 | 16.6 | 26.4 | 0 | 0.0 | none stopped |
| waits too long, can't be discouraged | 79.0 ±0.6 | 99.9 ±0.1 | 100.0 | 99.8 | 0 | 0.0 | none stopped |
| with her, no small wins | 65.5 ±0.5 | 77.2 ±0.6 | 100.0 | 54.4 | 0 | 1.3 | 0.0 |
| impatient, no small wins | 2.9 ±0.1 | 4.1 ±0.2 | 8.1 | 0.0 | 0 | 0.0 | none stopped |
| waits too long, no small wins | 60.7 ±0.6 | 78.4 ±0.6 | 100.0 | 56.7 | 0 | 1.3 | 0.0 |
| with her, small wins before | 76.8 ±0.5 | 99.8 ±0.1 | 100.0 | 99.7 | 132 | 0.0 | none stopped |
| impatient, small wins before | 3.7 ±0.2 | 8.8 ±0.3 | 12.3 | 5.4 | 518 | 0.0 | none stopped |
| waits too long, small wins before | 76.7 ±0.6 | 89.8 ±0.6 | 100.0 | 79.5 | 219 | 0.0 | none stopped |
| with her, small wins after | 65.5 ±0.5 | 79.5 ±0.6 | 100.0 | 59.0 | 4 | 1.2 | 28.5 |
| impatient, small wins after | 2.9 ±0.1 | 4.1 ±0.2 | 8.1 | 0.0 | 0 | 0.0 | none stopped |
| waits too long, small wins after | 60.7 ±0.6 | 78.4 ±0.6 | 100.0 | 56.7 | 4 | 1.3 | 0.0 |

At step 20,000, in points: B2, her before minus her with none +22.7 ±0.5. B3, her before minus her after +20.3 ±0.6. C3, her after minus her with none +2.3 ±0.2. C2, impatient minus waits too long, no small wins -74.3 ±0.6.
C1, waits too long, discouraged minus can't be discouraged -21.5 ±0.5.

### Failing costs 0.5%

| Child | Skill at 8,000 % | At 20,000 % | Quick | Slow | Small wins given | Skills it all but stopped trying, of 16 | Of those, mastered in the end % |
|---|---|---|---|---|---|---|---|
| with her, no small wins | 76.6 ±0.6 | 91.2 ±0.4 | 100.0 | 82.3 | 0 | 0.0 | 0.0 |
| impatient, no small wins | 3.7 ±0.2 | 5.8 ±0.3 | 11.3 | 0.2 | 0 | 0.0 | none stopped |
| waits too long, no small wins | 77.1 ±0.6 | 78.4 ±0.6 | 100.0 | 56.7 | 0 | 0.0 | 0.0 |
| with her, small wins before | 78.4 ±0.6 | 99.9 ±0.0 | 100.0 | 99.8 | 45 | 0.0 | none stopped |
| impatient, small wins before | 3.9 ±0.2 | 9.4 ±0.3 | 12.5 | 6.3 | 236 | 0.0 | none stopped |
| waits too long, small wins before | 77.9 ±0.6 | 91.1 ±0.5 | 100.0 | 82.3 | 92 | 0.0 | none stopped |
| with her, small wins after | 76.6 ±0.6 | 91.2 ±0.4 | 100.0 | 82.3 | 0 | 0.0 | 33.3 |
| impatient, small wins after | 3.7 ±0.2 | 5.8 ±0.3 | 11.3 | 0.2 | 0 | 0.0 | none stopped |
| waits too long, small wins after | 77.1 ±0.6 | 78.4 ±0.6 | 100.0 | 56.7 | 0 | 0.0 | 0.0 |

At step 20,000, in points: B2, her before minus her with none +8.8 ±0.4. B3, her before minus her after +8.8 ±0.4. C3, her after minus her with none +0.0 ±0.0. C2, impatient minus waits too long, no small wins -72.6 ±0.6.

### Failing costs 2%

| Child | Skill at 8,000 % | At 20,000 % | Quick | Slow | Small wins given | Skills it all but stopped trying, of 16 | Of those, mastered in the end % |
|---|---|---|---|---|---|---|---|
| with her, no small wins | 42.5 ±0.4 | 64.5 ±0.6 | 98.2 | 30.8 | 0 | 7.0 | 16.9 |
| impatient, no small wins | 1.7 ±0.1 | 2.8 ±0.1 | 5.5 | 0.0 | 0 | 15.8 | 0.1 |
| waits too long, no small wins | 31.4 ±0.6 | 58.4 ±0.7 | 85.7 | 31.1 | 0 | 7.7 | 12.5 |
| with her, small wins before | 75.3 ±0.5 | 99.8 ±0.1 | 100.0 | 99.6 | 321 | 0.0 | none stopped |
| impatient, small wins before | 3.6 ±0.2 | 8.3 ±0.3 | 12.1 | 4.6 | 1065 | 0.0 | none stopped |
| waits too long, small wins before | 75.2 ±0.6 | 88.9 ±0.6 | 100.0 | 77.8 | 469 | 0.0 | none stopped |
| with her, small wins after | 42.5 ±0.4 | 76.1 ±0.6 | 99.9 | 52.3 | 22 | 6.9 | 43.7 |
| impatient, small wins after | 1.7 ±0.1 | 3.2 ±0.1 | 6.4 | 0.0 | 44 | 14.8 | 0.4 |
| waits too long, small wins after | 31.4 ±0.6 | 76.0 ±0.6 | 96.1 | 56.0 | 24 | 7.6 | 50.0 |

At step 20,000, in points: B2, her before minus her with none +35.3 ±0.6. B3, her before minus her after +23.7 ±0.6. C3, her after minus her with none +11.6 ±0.5. C2, impatient minus waits too long, no small wins -55.7 ±0.7.

### A new way restores half the lost confidence

| Child | Skill at 8,000 % | At 20,000 % | Quick | Slow | Small wins given | Skills it all but stopped trying, of 16 | Of those, mastered in the end % |
|---|---|---|---|---|---|---|---|
| with her, no small wins | 67.0 ±0.5 | 87.0 ±0.6 | 100.0 | 74.0 | 0 | 0.0 | none stopped |
| impatient, no small wins | 5.4 ±0.2 | 9.3 ±0.4 | 18.5 | 0.2 | 0 | 0.0 | none stopped |
| waits too long, no small wins | 66.3 ±0.5 | 78.4 ±0.6 | 100.0 | 56.7 | 0 | 1.6 | 0.0 |
| with her, small wins before | 76.9 ±0.5 | 99.9 ±0.1 | 100.0 | 99.8 | 105 | 0.0 | none stopped |
| impatient, small wins before | 5.7 ±0.3 | 9.5 ±0.4 | 18.3 | 0.7 | 88 | 0.0 | none stopped |
| waits too long, small wins before | 77.2 ±0.6 | 90.1 ±0.6 | 100.0 | 80.3 | 205 | 0.0 | none stopped |
| with her, small wins after | 67.0 ±0.5 | 87.0 ±0.6 | 100.0 | 74.0 | 0 | 0.0 | none stopped |
| impatient, small wins after | 5.4 ±0.2 | 9.3 ±0.4 | 18.5 | 0.2 | 0 | 0.0 | none stopped |
| waits too long, small wins after | 66.3 ±0.5 | 78.4 ±0.6 | 100.0 | 56.7 | 4 | 1.4 | 0.0 |

At step 20,000, in points: B2, her before minus her with none +12.9 ±0.6. B3, her before minus her after +12.9 ±0.6. C3, her after minus her with none +0.0 ±0.0. C2, impatient minus waits too long, no small wins -69.0 ±0.6.

### All practice kept

| Child | Skill at 8,000 % | At 20,000 % | Quick | Slow | Small wins given | Skills it all but stopped trying, of 16 | Of those, mastered in the end % |
|---|---|---|---|---|---|---|---|
| with her, no small wins | 67.1 ±0.5 | 77.2 ±0.6 | 100.0 | 54.4 | 0 | 1.4 | 0.1 |
| impatient, no small wins | 50.0 ±0.0 | 52.2 ±0.2 | 100.0 | 4.4 | 0 | 0.3 | 0.0 |
| waits too long, no small wins | 60.7 ±0.6 | 78.4 ±0.6 | 100.0 | 56.7 | 0 | 1.3 | 0.0 |
| with her, small wins before | 77.0 ±0.6 | 100.0 ±0.0 | 100.0 | 100.0 | 128 | 0.0 | none stopped |
| impatient, small wins before | 53.6 ±0.2 | 100.0 ±0.0 | 100.0 | 100.0 | 194 | 0.0 | none stopped |
| waits too long, small wins before | 76.7 ±0.6 | 89.8 ±0.6 | 100.0 | 79.5 | 219 | 0.0 | none stopped |
| with her, small wins after | 67.1 ±0.5 | 79.8 ±0.6 | 100.0 | 59.6 | 4 | 1.3 | 29.3 |
| impatient, small wins after | 50.0 ±0.0 | 52.3 ±0.2 | 100.0 | 4.5 | 1 | 0.3 | 3.5 |
| waits too long, small wins after | 60.7 ±0.6 | 78.4 ±0.6 | 100.0 | 56.7 | 4 | 1.3 | 0.0 |

At step 20,000, in points: B2, her before minus her with none +22.8 ±0.6. B3, her before minus her after +20.2 ±0.6. C3, her after minus her with none +2.6 ±0.2. C2, impatient minus waits too long, no small wins -26.2 ±0.5.

## Full follow-up

| Small wins start when confidence is under | Parent goes to the dropped skill | Skill at 8,000 % | At 20,000 % | Small wins given |
|---|---|---|---|---|
| 5% | no | 65.6 ±0.4 | 79.6 ±0.6 | 4 |
| 5% | yes | 65.6 ±0.4 | 79.6 ±0.6 | 4 |
| 10% | no | 65.6 ±0.4 | 87.3 ±0.6 | 16 |
| 10% | yes | 65.6 ±0.4 | 87.4 ±0.6 | 16 |
| 20% | no | 68.8 ±0.5 | 97.1 ±0.3 | 47 |
| 20% | yes | 68.9 ±0.4 | 97.0 ±0.3 | 47 |
| 30% | no | 73.2 ±0.5 | 98.9 ±0.2 | 65 |
| 30% | yes | 73.0 ±0.5 | 99.1 ±0.1 | 64 |
| 40% | no | 74.7 ±0.5 | 99.5 ±0.1 | 82 |
| 40% | yes | 74.8 ±0.5 | 99.6 ±0.1 | 81 |
| 50% | no | 76.7 ±0.5 | 99.9 ±0.0 | 133 |
| 50% | yes | 76.7 ±0.5 | 99.9 ±0.1 | 133 |
