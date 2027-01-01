# A growing dot with a parent: predictions written before the runs (1 January 2027)

Where it came from: an expert in newborn care told Barak three things. Lead with the
strongest senses while the weaker ones grow. Early abilities get used up or must evolve,
because the next age is a different world. The parent changes tactics around the child.

## The world
- 8x8 board, three ages of 3,000 steps. At each new age the buttons change meaning, and a
  new 30% of squares behave oddly.
- Strong sense, touch: feels walls, always right, can't tell inner squares apart.
- Weak sense, sight: tells squares apart, but is wrong 80% of the time at birth, clearing
  by the end of age 1. Only sight can find the odd squares.
- The child uses whichever sense has been right more often lately.
- It is born loving the familiar and settles as it grows, as in Stage 0. If one of ITS OWN
  presses teaches it something, its taste moves towards presses like that one. Presses the
  parent chose don't change its taste. This is an assumption, and a second block drops it.
- The parent picks the button least tried on that square. It always leaves after age 2.
- The exam is every square and button in the age 3 world, where nobody helped.

## The parents
None. Steady: leads half of all presses, then leaves. Fading: starts at half and shrinks to
nothing. Steady at a quarter: the same total help as fading. Watchful: leads half the
presses, but only while the child's last 100 presses covered fewer than 50 different ones.

## What had been seen before this was committed
Only children WITHOUT a parent (40 seeds, 100-139). The habit rate (0.03) was picked there
because those children split between stuck and curious, leaving room to help or harm.
No run with a parent had been reported. One unit test ran two parents, and checked only
how many presses they led.

## Predictions (200 new seeds, 20000-20199, same worlds for every parent)

| ID | Prediction | Proved wrong if |
|---|---|---|
| G1 (main) | Alone in age 3, children of a fading parent score at least 5 points above children of the steady parent who led half to the end | Gap under 5, or its 95% interval includes 0 |
| G2 | Fading beats no parent by at least 10 points, alone in age 3 | Under 10 |
| G3 | Fading beats steady help of the same total by at least 3 points, alone in age 3. It is the letting go that matters, not the amount | Under 3 |
| G4 | While the parent is still there (end of age 2), steady scores at least as well as fading, so the harm is hidden until it leaves | Steady more than 1 point below fading |
| G5 | If taste is fixed for life, the kind of parent makes no lasting difference: fading and steady within 3 points, alone | 3 or more |
| G6 | Watchful is no worse than fading, alone (within 3 points) | More than 3 below |
| S1 | Touch first beats sight only by at least 10 points at step 500 | Under 10 |
| S2 | Touch only ends age 1 at least 10 points below touch first: the strong sense alone hits a ceiling | Under 10 |
| S3 | Clear sight from birth is no worse than sight that grows (within 2 points at the end of age 1), against the idea that early limits help. A weak test: here the senses don't compete for anything | More than 2 below |
| A1 | Memories that never weaken cost at least 5 points at the end of age 2: what was learned in one age gets in the way in the next | Under 5 |
