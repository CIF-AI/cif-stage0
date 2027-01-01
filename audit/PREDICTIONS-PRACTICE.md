# A world where skills take practice: predictions before the runs (1 January 2027)

## Barak's prediction, in his words
> I feel like the one for getting better wins, but I feel like... it now needs to be able to
> "change its mindset" at some point? Maybe at some points it should try maybe.. random or
> surprise? Based on plateauing at a certain trend...

(Typing slips tidied.) The mindset-changing dot is Barak's design. Claude chose its numbers.

## The world
- 8x8 board, four buttons, cut into 16 tiles of 2x2 squares. Each tile is one skill.
  Every press in a tile is one try at its skill, and the dot sees whether it got it right.
- Each world shuffles four kinds of skill over the tiles, four of each:
  - **Easy**: mastered in 5 tries.
  - **Steady**: improves a little with every try, mastered in 400.
  - **Slow start**: nothing to show for the first 200 tries, then improves, mastered in 400.
  - **Impossible**: never improves.
- Skill is the chance of getting it right. There is no forgetting.
- Mastering everything takes about 3,220 tries in the right places, and a dot has 5,000 steps.
  So where it spends its time matters. This world was designed to give "getting better" a fair
  chance, so a win here would not show that it wins everywhere.
- 100 random steps first, same settling as before. 1,000 worlds, seeds 90000-90999.
  Nothing had been run when this was committed except unit tests.

## The dots
Each looks at the tile every button leads to.
- **Random**: presses anything.
- **Least tried**: the tile it has practised least.
- **Surprise**: the tile where it was wrong most often in its last 20 tries.
- **Getting better**: the tile where its mistakes are falling fastest (older half minus
  recent half of its last 100 tries there, once it has 20). If none are, it is random.
- **Getting better, mindset to random**: as above. But when the improvement it has felt,
  averaged over its last 100 steps, drops under 5 points, it goes random for 50 steps, then
  starts afresh.
- **Getting better, mindset to surprise**: the same, but it seeks surprise for those 50 steps.
- Also run, no predictions: mindset to least tried, 200-step spells, and a 10-point trigger.

## Predictions
Main measure: average skill over the 12 learnable tiles at step 5,000. "Beats" means the 95%
range of the paired difference is above 0.

| ID | Whose | Prediction | Proved wrong if |
|---|---|---|---|
| B1 | Barak | Getting better beats random, least tried and surprise | Any one is not clearly below it |
| B2 | Barak | Changing mindset helps: at least one of the two versions beats plain getting better | Neither does |
| C1 | Claude | Plain getting better neglects slow starters: 10 or more points below its steady skills | Under 10 |
| C2 | Claude | Mindset to random beats mindset to surprise, which is pulled to the impossible | Not clearly above 0 |
| C3 | Claude | Surprise comes last of the four plain dots | Any one is not clearly above it |
