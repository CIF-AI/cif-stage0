# Harder test: predictions written before the runs (1 January 2027)

Question: is the discovery a fact about learning, or a quirk of a memory table?

New learner: a small neural network (32 hidden units). Its own certainty replaces
"how often have I seen this?". Everything else matches Stage 0: 5x5 board, 100 random
warm-up steps, same cooling, 5000 steps. 40 seeds (9000-9039).
The learning rate (0.01) was chosen on seeds 100-115 from RANDOM presses only.
No seeking or curious result had been looked at when this file was committed.

Two networks:
- "squares": nothing tells it that squares are alike.
- "row+col": it sees row and column separately, so a lesson can carry to new squares.

| ID | Prediction | Proved wrong if |
|---|---|---|
| N1 (main) | squares: seeking what it is sure of scores at least 10 points below random on the exam | Gap under 10. The discovery is then a quirk of the table |
| N2 | squares, seeking: recent score beats exam by over 15 points | 15 or less |
| N3 | squares, seeking without cooling: within 5 points of random | Further away |
| N4 | row+col: the gap is smaller than in N1, because it can generalise | Same or larger |
| N5 | squares, seeking, no practice of old memories: final exam is over 5 points below its own best (it forgets); random is not | Either part fails |
| N6 | One row moves at random: seeking the UNSURE scores over 5 points below random pressing, because it is drawn to noise (the "noisy TV") | Gap of 5 or less |
| N7 | No random row: seeking the unsure is within 2 points of random or better | Worse than that |
