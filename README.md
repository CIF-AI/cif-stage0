# The dot that stopped learning

A tiny learner that was right every time and knew only three quarters of its world.

- **Play with it:** https://learning.thexi.dev
- **Read the write-up:** [paper/stopped-learning.pdf](paper/stopped-learning.pdf)
- **See what we got wrong:** [audit/AUDIT.md](audit/AUDIT.md) and [audit/results-parent.md](audit/results-parent.md)

## Run it
You need [Rust](https://rustup.rs). No data, GPU or accounts.

    cargo test --release
    cargo run --release --example falsify                        # remove one ability at a time
    cargo run --release --example neural -- main                 # the same idea in a small neural network
    cargo run --release --example parent -- main                 # a growing dot with a parent
    cargo run --release --example progress                       # seek what you are getting better at, then gain a new ability
    cargo run --release --example noise                          # a quarter of the world is static that can't be learned
    cargo run --release --example practice                       # skills that take practice, and a change of mindset
    cargo run --release --example another_way                    # when to try another way to learn the same thing
    cargo run --release --example giving_up                      # a child who tries less after failing
    cargo run --release --example parent -- corrected 50000 2000 # the numbers in the write-up, about 2 minutes

## Try your own experiment
1. **Ask one question you could be wrong about.** "What happens if the dot gets bored?" works. "Is curiosity good?" is too vague.
2. **Write your prediction first, with a number.** Say what result would prove you wrong. Save it, or commit it, before you run anything. [Ours](audit/PREDICTIONS-PARENT.md) failed, and that taught us the most.
3. **Change one thing.** Start from `examples/parent.rs`: its `Setup` holds every choice in one place.
4. **Score everything, not only what the dot chose to do.** That mistake is what this project is about.
5. **Repeat it in many worlds.** 200 is a fair start. If the uncertainty (±) is wider than the difference you care about, run more.
6. **When a result surprises you, suspect your own code first.** We found a flaw that way.

Some questions nobody here has answered:
- Seeking what you are *getting better at* did no better than pressing at random in [our simple world](audit/results-progress.md). It also lost to random, and to trying the least tried, when [a quarter of the world was static](audit/results-noise.md). When [skills take practice](audit/results-practice.md), switching to surprise for a while on a plateau beat every other dot, but a plain timer did almost as well. A better sign of being stuck may be ["this is taking longer than it should"](audit/results-another-way.md), which needs experience.
- A [discouraged child](audit/results-giving-up.md) was saved by small wins given before it stopped trying, and mostly not by the same wins given after. What if the praise is empty and the win isn't real?
- Does a child with only its weaker sense really end up more curious? We saw it once, by accident.
- What if two dots can copy each other?
- What if the parent is sometimes wrong?

## What not to conclude
These are toy worlds. They say nothing about how to raise real children, and the main ideas were known before us. The write-up names the earlier work.

## Reuse
Code: [MIT](LICENSE). Writing: [CC BY 4.0](LICENSE-WRITING.md). Use either, with credit. If you run an experiment, [open an issue](https://github.com/CIF-AI/cif-stage0/issues) and tell us what you predicted and what happened.

## Older files
`RESEARCH.md` and `paper/bootstrap.*` are earlier records. Several claims in them did not survive testing.
