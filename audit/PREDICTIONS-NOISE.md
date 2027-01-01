# A world with a part that can't be learned: predictions before the runs (1 January 2027)

## Barak's prediction, in his words
> I think the one that seeks new and random may be better than the one that seeks what it is
> getting better at? Honestly this one I'm not too sure. Also... maybe random may win here,
> given that there is no pattern to try and find?

(Typing slips tidied.)

## The design
- 8x8 world, four buttons, 5,000 steps, 100 random steps first, same settling as before.
- Every press moves the dot as usual and shows it a picture. In most of the world the same
  press always shows the same picture, so one look teaches it. In the top-left quarter the
  picture is random every time (one of 1,000). Nothing there can be learned.
- The exam covers only the 192 presses that can be learned.
- New in this experiment: each dot also looks one step ahead. It adds up how interesting a
  press is and how interesting the place it leads to is. Without that, no dot could be drawn
  towards the static, and the test would be too kind.
- 1,000 worlds, seeds 80000-80999. Nothing had been run when this was committed except unit tests.

## The dots
- **Random**: presses anything.
- **New**: the press it has tried least. This is what "new" has meant in every experiment so far.
- **Surprise**: the press that surprised it last time. Another common meaning of "new".
- **Progress**: the quarter of the board where surprises are going DOWN (older half of its
  last 20 presses there, minus the recent half). No improvement anywhere means random.

## A flaw in the last experiment
`progress.rs` called a button's share of recent surprises "progress". Where everything can be
learned, each surprise is a real lesson, so the two are close. In static they are not. That
old score is run here as "recent surprises, by button".

## Barak's prediction, made testable (Claude chose the measures)
Main measure: share of the learnable world known at step 1,000. "Better" means the 95% range
of the paired difference is above 0.

| ID | Prediction | Proved wrong if |
|---|---|---|
| B1 | New beats progress | Not clearly above 0 |
| B2 | Random beats progress | Not clearly above 0 |
| B3 | Random comes first of the four (he was unsure) | Any of the other three is clearly above it |

## Claude's predictions
| ID | Prediction | Proved wrong if |
|---|---|---|
| C1 | Surprise gets caught: over half of its first 1,000 steps are in the static | Half or less |
| C2 | Surprise comes last of the four | Any of the others is not clearly above it |
| C3 | New comes first: static stops being new once it has been tried often | Any of the others is not clearly below it |
| C4 | Progress beats random (this disagrees with B2) | Not clearly above 0 |
