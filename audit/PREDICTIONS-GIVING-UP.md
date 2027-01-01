# A child who can give up: predictions before the runs (1 January 2027)

## Barak's prediction, in his words
Asked what happens if failing makes a child try less, and what could bring that child back:
> Then it's the end. You have to make sure the child doesn't give up.

(Typing slips tidied.)

## The world
The same as `PREDICTIONS-ANOTHER-WAY.md`, with half the practice kept when a way is left, plus:
- The child has a **confidence** in each skill, starting at 1. Each failure takes 1% of it away.
  Each success closes a fifth of the gap back to 1.
- On a skill, the child only tries with a chance equal to that confidence. Otherwise the step
  passes and nothing is learned. It is also less drawn to skills it has lost confidence in.
- Confidence never reaches zero, so giving up is NOT programmed to be the end. That is tested.
- A parent can give a **small win**: one step spent on something the child can do. It counts as
  a success for confidence and teaches nothing. It only works while the child is at that skill.
  - **Steps in before**: a small win whenever confidence there is under 50%.
  - **Steps in after**: waits until the child has all but stopped (under 5%), then gives small
    wins until it is back to 50%.
- 20,000 steps. 1,000 worlds, seeds 110000-110999. Only unit tests had been run when this was
  committed.

## Predictions
Measure: average skill at step 20,000, unless stated. "Clearly" means the 95% range of the
paired difference excludes 0. Claude turned Barak's words into B1 to B3.

| ID | Whose | Prediction | Proved wrong if |
|---|---|---|---|
| B1 | Barak | Giving up is the end: with her and no small wins, under 10% of the skills where confidence fell under 5% before mastery are ever mastered | 10% or more |
| B2 | Barak | Making sure it doesn't give up matters: her with small wins before beats her without | Not clearly |
| B3 | Barak | Afterwards is too late: stepping in before beats stepping in after | Not clearly |
| C1 | Claude | Discouragement turns waiting too long from a delay into harm: at least 20 points worse than the same parent with a child who can't be discouraged | Under 20 |
| C2 | Claude | The impatient parent's child still ends lowest of the three without small wins | Not clearly below the one who waits too long |
| C3 | Claude | Stepping in after still works: it wins back at least half of what stepping in before does (this disagrees with B3's spirit) | Under half |

## Assumptions to vary, chosen now
The same children with failures costing 0.5% and 2%, with a new way restoring half the lost
confidence, and with all the practice kept.
