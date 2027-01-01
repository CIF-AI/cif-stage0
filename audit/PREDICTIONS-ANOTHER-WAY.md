# Finding another way: predictions before the runs (1 January 2027)

## Where it comes from
An expert in newborn care, as Barak passed it on: if something seems to be taking longer than
expected, she shifts to finding another way to help the child overcome the obstacle.

## Barak's prediction, in his words
> I think the one who waits too long may not necessarily do more harm but they may discourage
> further learning? Meaning it would take longer for the child to learn? Actually not fully
> sure about all these!

(Typing slips tidied. He was answering: which does more harm, the impatient parent or the one
who waits too long? He did not say which child would do best.)

## The world
- 8x8 board, 16 tiles, one skill each: 8 quick and 8 slow, shuffled.
- Each skill has three ways to learn it. For each child, each way works or never will
  (50% each, with at least one that works). Nobody is told which.
- A way that works shows nothing at first, then improves to mastery. Quick skills show
  nothing for about 20 tries and take 40 more. Slow ones show nothing for about 150 and take
  150 more. The silent part varies by up to 30% either way.
- Leaving a way loses half the practice put into it. Skill already shown is kept.
- 20,000 steps. 1,000 worlds, seeds 100000-100999. Nothing had been run when this was
  committed except unit tests.

## The children
All move around the board by the same rule, the mindset-changing dot from the last experiment.
Only the rule for changing the WAY differs. "No sign" means under 15% right in its last 20
tries at this way.

| Child | Changes to the next way when |
|---|---|
| Alone | Never |
| Alone, tries another way | No sign after 20 tries |
| With her | No sign after 1.5 times what such a skill usually takes to show |
| Impatient parent | The same, at half the usual time |
| Waits too long | The same, at 5 times the usual time |
| Timer | Every 100 tries, whatever is happening |
| Same patience for everything | No sign after 130 tries, about her average. She knows more than this one only in knowing which skills are slow |

## Predictions
Main measure: average skill at step 8,000. "Clearly" means the 95% range of the paired
difference excludes 0. Claude chose the measures, and B1 to B3 are Claude's reading of Barak.

| ID | Whose | Prediction | Proved wrong if |
|---|---|---|---|
| B1 | Barak | Waiting too long makes learning take longer than with her: more steps to reach 50% average skill | Not clearly more |
| B2 | Barak | Waiting too long does no more harm than impatience: average skill at step 20,000 is not below the impatient parent's | Clearly below |
| B3 | Barak | It is mostly a delay: by step 20,000 that child is within 5 points of the child with her | Further behind |
| C1 | Claude | The child with her does best of all seven at step 8,000 | Any other is not clearly below |
| C2 | Claude | Knowing which skills are slow is worth 3 points or more over the same patience for everything | Under 3 |
| C3 | Claude | The child who tries another way alone learns the slow skills worse than the child who never changes | Not clearly worse |

Not in this model: feelings. "Discourage" is tested only as learning taking longer.
