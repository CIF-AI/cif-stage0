# A dot that seeks what it is getting better at: predictions before the runs (1 January 2027)

## Barak's prediction, in his words
> I can't say about the exact percentage but it would learn [more] than the comparison but
> eventually reach a plateau until it finds a new ability to experiment with.

(Typing slips tidied. The comparison is the familiar-seeking dot, at 48% in this world.)

## The design
- 8x8 world, four buttons, 5,000 steps, same warm-up and settling as Stage 0.
- The dot remembers, for each button, how many of its last 20 presses taught it something.
  It prefers the button with the highest share. When nothing is improving, every button
  looks equal and it presses at random.
- At step 5,000 it gains a new ability: four more buttons that jump two squares. Nothing
  tells it they are there, and it doesn't get another random warm-up. It runs 5,000 more steps.
- The same is done for dots that seek the familiar, the new, and nothing.
- 1,000 worlds, seeds 70000-70999. No run of this experiment had been looked at when this
  file was committed. Only the two unit tests had been run.

## Barak's prediction, made testable (Claude chose the cut-offs)
| ID | Prediction | Proved wrong if |
|---|---|---|
| B1 | It learns more than the familiar-seeking dot by step 5,000 | The difference is not clearly above 0 |
| B2 | It reaches a plateau before the new ability arrives | It still gains 1 point or more over the last 1,000 steps |
| B3 | The new ability starts it learning again | It knows under 50% of the new ability by step 10,000 |

## Claude's additions
| ID | Prediction | Proved wrong if |
|---|---|---|
| C1 | The plateau is mastery, not being stuck: at least 95% of the world is known | Under 95% |
| C2 | The familiar-seeking dot hardly touches the new ability: under 10% known | 10% or more |
| C3 | Progress is no better than random by step 5,000 in so small a world (within 2 points) | Further apart |
