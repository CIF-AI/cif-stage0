//! A world where skills take practice, and a dot that changes its mindset when it plateaus.
//! Design and predictions: audit/PREDICTIONS-PRACTICE.md
//! Usage: cargo run --release --example practice -- [worlds] [after]
//! `after` runs the follow-up written after the main results were seen: a timer control and other worlds.
use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use std::collections::VecDeque;

const N: usize = 8;
const STEPS: usize = 5000;
const WARMUP: usize = 100;
const MARK: usize = 50;
const LOOKBACK: usize = 100;

#[derive(Clone, Copy, PartialEq)]
enum Seeks { Random, Least, Surprise, Better }
/// What to switch to on a plateau, for how long, and how little improvement counts as one.
#[derive(Clone, Copy)]
struct Switch { to: Seeks, spell: usize, under: f64, timer: Option<usize> }
/// Tiles of each kind: easy, steady, slow start, impossible.
type Mix = [usize; 4];
const MAIN: Mix = [4, 4, 4, 4];

fn press(s: usize, b: usize) -> usize {
    let (r, c) = (s / N, s % N);
    match b { 0 => r.saturating_sub(1) * N + c, 1 => r * N + (c + 1).min(N - 1), 2 => (r + 1).min(N - 1) * N + c, _ => r * N + c.saturating_sub(1) }
}
fn tile(s: usize) -> usize { s / N / 2 * 4 + s % N / 2 }
/// Kinds: 0 easy, 1 steady, 2 slow start, 3 impossible.
fn skill(kind: usize, tries: usize) -> f64 {
    let t = tries as f64;
    match kind { 0 => (t / 5.0).min(1.0), 1 => (t / 400.0).min(1.0), 2 => ((t - 200.0) / 200.0).clamp(0.0, 1.0), _ => 0.0 }
}
/// How far mistakes have fallen: older half minus recent half.
fn falling(q: &VecDeque<bool>) -> f64 {
    if q.len() < 20 { return 0.0; }
    let h = q.len() / 2;
    let share = |it: &mut dyn Iterator<Item = &bool>, n: usize| it.filter(|x| **x).count() as f64 / n as f64;
    (share(&mut q.iter().take(h), h) - share(&mut q.iter().skip(h), q.len() - h)).max(0.0)
}

/// Every MARK steps: average skill at [easy, steady, slow], steps in the impossible, steps in another mindset.
fn run(seeks: Seeks, switch: Option<Switch>, mix: Mix, seed: u64) -> Vec<[f64; 5]> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut kinds: Vec<usize> = (0..4).flat_map(|k| vec![k; mix[k]]).collect();
    kinds.shuffle(&mut rng);
    let mut tries = [0usize; 16];
    let mut wrong: Vec<VecDeque<bool>> = vec![VecDeque::new(); 16];
    let (mut better, mut surprise) = ([0f64; 16], [1f64; 16]); // an untried tile counts as surprising
    let mut felt: VecDeque<f64> = VecDeque::new();
    let (mut s, mut heat, mut since, mut spell, mut lost, mut away) = (N / 2 * N + N / 2, 2.0f64, 0usize, 0usize, 0f64, 0f64);
    let mut out = vec![];
    for step in 0..STEPS {
        let mut now = seeks;
        if let Some(w) = switch {
            if spell > 0 { spell -= 1; if spell == 0 { felt.clear(); since = 0; } }
            else if let Some(gap) = w.timer { since += 1; if step >= WARMUP && since > gap { spell = w.spell; } }
            else if step >= WARMUP && felt.len() == LOOKBACK && felt.iter().sum::<f64>() / (LOOKBACK as f64) < w.under { spell = w.spell; }
            if spell > 0 { now = w.to; away += 1.0; }
        }
        let b = if step < WARMUP || now == Seeks::Random { rng.gen_range(0..4) } else {
            let want: Vec<f64> = (0..4).map(|b| {
                let t = tile(press(s, b));
                (match now { Seeks::Least => -(tries[t] as f64 + 1.0).ln(), Seeks::Surprise => surprise[t], _ => better[t] }) / heat
            }).collect();
            let mx = want.iter().cloned().fold(f64::MIN, f64::max);
            let e: Vec<f64> = want.iter().map(|x| (x - mx).exp()).collect();
            let mut r = rng.gen::<f64>() * e.iter().sum::<f64>();
            let mut pick = 3;
            for (i, x) in e.iter().enumerate() { if r < *x { pick = i; break; } r -= x; }
            pick
        };
        let t = tile(s);
        let miss = rng.gen::<f64>() >= skill(kinds[t], tries[t]);
        tries[t] += 1;
        if kinds[t] == 3 { lost += 1.0; }
        let q = &mut wrong[t];
        q.push_back(miss);
        if q.len() > 100 { q.pop_front(); }
        better[t] = falling(q);
        surprise[t] = { let n = q.len().min(20); q.iter().rev().take(n).filter(|x| **x).count() as f64 / n as f64 };
        if spell == 0 { felt.push_back(better[t]); if felt.len() > LOOKBACK { felt.pop_front(); } }
        if step >= WARMUP { heat = (heat * 0.995).max(0.01); }
        s = press(s, b);
        if (step + 1) % MARK == 0 {
            let mut o = [0.0, 0.0, 0.0, lost, away];
            for i in 0..16 { if kinds[i] < 3 { o[kinds[i]] += skill(kinds[i], tries[i]) / mix[kinds[i]] as f64; } }
            out.push(o);
        }
    }
    out
}

fn stat(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    (m, 1.96 * (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt())
}

fn main() {
    let worlds: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(1000);
    let to = |to, spell, under| Some(Switch { to, spell, under, timer: None });
    use Seeks::*;
    if std::env::args().nth(2).is_some() { return after(worlds); }
    let all = [("random", Random, None), ("least tried", Least, None), ("surprise", Surprise, None), ("getting better", Better, None),
        ("mindset to random", Better, to(Random, 50, 0.05)), ("mindset to surprise", Better, to(Surprise, 50, 0.05)),
        ("mindset to least tried", Better, to(Least, 50, 0.05)),
        ("mindset to random, 200 steps", Better, to(Random, 200, 0.05)), ("mindset to surprise, 200 steps", Better, to(Surprise, 200, 0.05)),
        ("mindset to random, 10-point trigger", Better, to(Random, 50, 0.10)), ("mindset to surprise, 10-point trigger", Better, to(Surprise, 50, 0.10))];
    println!("| Dot | Average skill at 5,000 % | Easy | Steady | Slow start | Time in the impossible % | Time in other mindset % |\n|---|---|---|---|---|---|---|");
    let at = |step: usize| step / MARK - 1;
    let mean = |x: &[f64; 5]| 100.0 * (x[0] + x[1] + x[2]) / 3.0;
    let mut keep = vec![];
    for (name, s, w) in all {
        let v: Vec<_> = (0..worlds).map(|i| run(s, w, MAIN, 90000 + i)).collect();
        let end: Vec<f64> = v.iter().map(|r| mean(&r[at(STEPS)])).collect();
        let part = |j: usize, k: f64| stat(&v.iter().map(|r| r[at(STEPS)][j] * k).collect::<Vec<_>>());
        let (a, ae) = stat(&end);
        let ((st, se), (sl, le)) = (part(1, 100.0), part(2, 100.0));
        println!("| {name} | {a:.1} ±{ae:.1} | {:.1} | {st:.1} ±{se:.1} | {sl:.1} ±{le:.1} | {:.1} | {:.1} |", part(0, 100.0).0, part(3, 0.02).0, part(4, 0.02).0);
        keep.push((name, end, v));
    }
    println!("\nPaired differences at step 5,000, in points\n");
    for (a, b) in [(3, 0), (3, 1), (3, 2), (4, 3), (5, 3), (4, 5), (0, 2), (1, 2), (4, 1), (5, 1), (6, 1)] {
        let (m, e) = stat(&keep[a].1.iter().zip(&keep[b].1).map(|(x, y)| x - y).collect::<Vec<_>>());
        println!("- {} minus {}: {m:+.2} ±{e:.2}", keep[a].0, keep[b].0);
    }
    println!("\nAverage skill over time, %\n\n| Step | Random | Least tried | Surprise | Getting better | To random | To surprise |\n|---|---|---|---|---|---|---|");
    for step in [100, 500, 1000, 1500, 2000, 2500, 3000, 3500, 4000, 4500, 5000] {
        let c: Vec<String> = (0..6).map(|i| format!("{:.1}", stat(&keep[i].2.iter().map(|r| mean(&r[at(step)])).collect::<Vec<_>>()).0)).collect();
        println!("| {step} | {} |", c.join(" | "));
    }
}

/// Written after the main results. Is it noticing the plateau that helps, or any dose of surprise?
fn after(worlds: u64) {
    use Seeks::*;
    let plateau = |spell, under| Some(Switch { to: Surprise, spell, under, timer: None });
    let timed = |spell, gap| Some(Switch { to: Surprise, spell, under: 0.0, timer: Some(gap) });
    let dots = [("random", Random, None), ("least tried", Least, None), ("getting better", Better, None),
        ("surprise on a plateau, 50 steps", Better, plateau(50, 0.05)), ("surprise on a timer, 50 steps", Better, timed(50, 200)),
        ("surprise on a plateau, 200 steps", Better, plateau(200, 0.05)), ("surprise on a timer, 200 steps", Better, timed(200, 300))];
    for (title, mix) in [("Same world", MAIN), ("No slow starters", [4, 8, 0, 4]), ("Nothing impossible", [6, 5, 5, 0]), ("Half impossible", [2, 3, 3, 8])] {
        println!("\n### {title} {mix:?}\n\n| Dot | Average skill at 2,500 % | At 5,000 % | Time in other mindset % |\n|---|---|---|---|");
        let score = |x: &[f64; 5]| 100.0 * (0..3).map(|k| x[k] * mix[k] as f64).sum::<f64>() / (mix[0] + mix[1] + mix[2]) as f64;
        let mut ends = vec![];
        for (name, s, w) in dots {
            let v: Vec<_> = (0..worlds).map(|i| run(s, w, mix, 95000 + i)).collect();
            let end: Vec<f64> = v.iter().map(|r| score(&r[STEPS / MARK - 1])).collect();
            let ((h, he), (a, ae)) = (stat(&v.iter().map(|r| score(&r[STEPS / 2 / MARK - 1])).collect::<Vec<_>>()), stat(&end));
            println!("| {name} | {h:.1} ±{he:.1} | {a:.1} ±{ae:.1} | {:.1} |", stat(&v.iter().map(|r| r[STEPS / MARK - 1][4] * 0.02).collect::<Vec<_>>()).0);
            ends.push(end);
        }
        let d = |a: usize, b: usize| { let (m, e) = stat(&ends[a].iter().zip(&ends[b]).map(|(x, y)| x - y).collect::<Vec<_>>()); format!("{m:+.1} ±{e:.1}") };
        println!("\nPlateau minus timer: {} (50 steps), {} (200 steps). Plateau, 50 steps, minus least tried: {}.", d(3, 4), d(5, 6), d(3, 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skills_grow_as_described() {
        assert_eq!([skill(0, 5), skill(1, 200), skill(2, 200), skill(2, 300), skill(2, 400), skill(3, 9999)], [1.0, 0.5, 0.0, 0.5, 1.0, 0.0]);
        for t in 0..16 { assert_eq!((0..N * N).filter(|s| tile(*s) == t).count(), 4); }
    }
    #[test]
    fn only_falling_mistakes_count_as_getting_better() {
        let q = |f: fn(usize) -> bool| (0..100).map(f).collect::<VecDeque<_>>();
        assert_eq!([falling(&q(|_| true)), falling(&q(|i| i < 50)), falling(&q(|i| i >= 50))], [0.0, 1.0, 0.0]);
    }
}
