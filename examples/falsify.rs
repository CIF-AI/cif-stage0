//! Runs the tests in audit/PREDICTIONS.md. Usage: cargo run --release --example falsify
use cif_stage0::{agent::Stage0Agent, config::M0Config, exam::exam, grid::Grid, other::OtherPolicy, world::MicroWorld};
use std::collections::HashMap;

const SEEDS: u64 = 40;

#[derive(Clone, Copy, PartialEq)]
enum Cut { Nothing, Squares, NearestMatch, MajorityVote, IgnoreOther, Storing }

/// Exam and recent score at the end of one run.
fn run(c: &M0Config, cut: Cut) -> (f64, f64) {
    let mut w = MicroWorld::with_other(c.world_size, c.noise, c.seed, false, 10, c.other_policy, c.other_seed, 5);
    let mut ag = Stage0Agent::new(c.clone());
    let blank = Grid::filled(c.world_size, c.world_size, 0);
    let mut latest: HashMap<(u8, Grid), Grid> = HashMap::new();
    for _ in 0..c.max_episodes {
        let real = w.observe();
        // "Squares" removed: every situation looks the same to the agent.
        let seen = if cut == Cut::Squares { blank.clone() } else { real };
        let act = ag.select_action(&seen, &[]);
        let guess = ag.predict_path_a(act, &seen);
        w.apply(act);
        let after = w.observe();
        let hit = guess.as_ref() == Some(&after);
        if cut == Cut::Storing { continue; }
        latest.insert((act, seen.clone()), after.clone());
        ag.record(act, seen, after, hit, hit, hit, false, &[], false, false);
    }
    let n = c.world_size;
    let score = if c.other_policy != OtherPolicy::None {
        // Average over every place the other dot could be.
        let mut sum = 0.0;
        for r in 0..n { for q in 0..n {
            sum += exam(n, |a, s| {
                let mut s = s.clone();
                if s.get(r, q) != Some(1) { s.set(r, q, 2); }
                if cut == Cut::IgnoreOther { ag.predict_path_a(a, &s) } else { ag.predict_self(a, &s) }
            });
        }}
        sum / (n * n) as f64
    } else {
        exam(n, |a, s| match cut {
            Cut::Squares => ag.predict_path_a(a, &blank),
            Cut::NearestMatch => ag.memory.retrieve_exact(a, s).cloned(),
            Cut::MajorityVote => latest.get(&(a, s.clone())).cloned(),
            _ => ag.predict_path_a(a, s),
        })
    };
    (score, ag.recent_accuracy())
}

fn report(name: &str, c: M0Config, cut: Cut) {
    let threads: Vec<_> = (0..4u64).map(|t| {
        let c = c.clone();
        std::thread::spawn(move || (0..SEEDS).filter(|s| s % 4 == t).map(|s| {
            run(&M0Config { seed: 5000 + s, other_seed: 7000 + s, ..c.clone() }, cut)
        }).collect::<Vec<_>>())
    }).collect();
    let v: Vec<(f64, f64)> = threads.into_iter().flat_map(|t| t.join().unwrap()).collect();
    let n = v.len() as f64;
    let m = v.iter().map(|x| x.0).sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x.0 - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    let lo = v.iter().map(|x| x.0).fold(f64::MAX, f64::min);
    let hi = v.iter().map(|x| x.0).fold(0.0, f64::max);
    let rec = v.iter().map(|x| x.1).sum::<f64>() / n;
    println!("| {name} | {:.1} | ±{:.1} | {:.0}-{:.0} | {:.1} |", 100.0 * m, 196.0 * sd / n.sqrt(), 100.0 * lo, 100.0 * hi, 100.0 * rec);
}

fn main() {
    let d = M0Config::default;
    println!("| Run | Exam % | 95% interval | Range | Recent score % |\n|---|---|---|---|---|");
    report("Baseline", d(), Cut::Nothing);
    report("P1a cannot tell squares apart", d(), Cut::Squares);
    report("P1b no nearest-match guess", d(), Cut::NearestMatch);
    let noisy = M0Config { noise: 0.2, ..d() };
    report("20% noise, majority vote", noisy.clone(), Cut::Nothing);
    report("P2b 20% noise, latest outcome only", noisy, Cut::MajorityVote);
    for steps in [1000, 5000] {
        let o = M0Config { other_policy: OtherPolicy::Random, self_model_enabled: true, max_episodes: steps, ..d() };
        report(&format!("Random other dot ignored, {steps} steps"), o.clone(), Cut::Nothing);
        report(&format!("P3b other dot NOT ignored, {steps} steps"), o, Cut::IgnoreOther);
    }
    report("P4 nothing stored", d(), Cut::Storing);
    report("P5a no preference (random)", M0Config { curiosity_weight: 0.5, ..d() }, Cut::Nothing);
    report("D1 seeking, never cools", M0Config { temperature_decay: 1.0, ..d() }, Cut::Nothing);
    report("D2 seeking, 50% noise", M0Config { noise: 0.5, ..d() }, Cut::Nothing);
    for cw in [0.0, 0.1, 0.25, 0.4, 0.45, 0.5, 0.55, 0.6, 0.75, 1.0] {
        report(&format!("D4 curiosity {cw}"), M0Config { curiosity_weight: cw, ..d() }, Cut::Nothing);
    }
    report("D6 8x8 seeking", M0Config { world_size: 8, ..d() }, Cut::Nothing);
    report("D6 8x8 curious", M0Config { world_size: 8, curiosity_weight: 1.0, ..d() }, Cut::Nothing);
    // Not in PREDICTIONS.md: added after seeing P3b, to see how much of it comes from seeking.
    let o = M0Config { other_policy: OtherPolicy::Random, self_model_enabled: true, curiosity_weight: 0.5, ..d() };
    report("Follow-up: other dot NOT ignored, random presses, 5000 steps", o, Cut::IgnoreOther);
}
