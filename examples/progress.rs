//! A dot that seeks what it is getting better at. Then it gains a new ability.
//! Design and predictions: audit/PREDICTIONS-PROGRESS.md
//! Usage: cargo run --release --example progress -- [worlds]
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::collections::VecDeque;

const N: usize = 8;
const PHASE: usize = 5000;
const WARMUP: usize = 100;
const MARK: usize = 50;

#[derive(Clone, Copy, PartialEq)]
enum Seeks { Familiar, Random, New, Progress { window: usize, by_area: bool }, Falling }

/// Buttons 0-3 move one square. Buttons 4-7, the new ability, jump two. Walls stop both.
fn press(s: usize, b: usize) -> usize {
    let (mut r, mut c) = (s / N, s % N);
    for _ in 0..1 + b / 4 {
        match b % 4 { 0 => r = r.saturating_sub(1), 1 => c = (c + 1).min(N - 1), 2 => r = (r + 1).min(N - 1), _ => c = c.saturating_sub(1) }
    }
    r * N + c
}

/// Facts known (out of 256 each) about the old buttons and the new ones, every MARK steps.
fn run(seeks: Seeks, seed: u64) -> Vec<[f64; 2]> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut memory: Vec<Option<usize>> = vec![None; N * N * 8];
    let mut tries = vec![0f64; N * N * 8];
    // Progress is kept per button (optionally per button and quarter of the board).
    let area = |s: usize, by: bool| if by { (s / N) / (N / 2) * 2 + (s % N) / (N / 2) } else { 0 };
    let mut news: Vec<VecDeque<bool>> = vec![VecDeque::new(); 8 * 4];
    let (mut s, mut heat, mut known) = (N / 2 * N + N / 2, 2.0f64, [0f64; 2]);
    let mut out = vec![];
    for step in 0..2 * PHASE {
        let buttons = if step < PHASE { 4 } else { 8 };
        let b = if step < WARMUP || seeks == Seeks::Random { rng.gen_range(0..buttons) } else {
            let want: Vec<f64> = (0..buttons).map(|b| {
                let f = (tries[s * 8 + b] + 1.0).ln();
                (match seeks {
                    Seeks::Familiar => f,
                    Seeks::New => -f,
                    // Added after the runs, see audit/results-noise.md: surprises going down, not just recent surprises.
                    Seeks::Falling => {
                        let q = &news[b * 4];
                        let n = |skip: usize| q.iter().skip(skip).take(10).filter(|x| **x).count() as f64;
                        if q.len() < 20 { 0.0 } else { ((n(0) - n(10)) / 10.0).max(0.0) }
                    }
                    Seeks::Random => 0.0,
                    Seeks::Progress { by_area, .. } => {
                        let q = &news[b * 4 + area(s, by_area)];
                        if q.is_empty() { 0.0 } else { q.iter().filter(|x| **x).count() as f64 / q.len() as f64 }
                    }
                }) / heat
            }).collect();
            let mx = want.iter().cloned().fold(f64::MIN, f64::max);
            let e: Vec<f64> = want.iter().map(|x| (x - mx).exp()).collect();
            let mut r = rng.gen::<f64>() * e.iter().sum::<f64>();
            let mut pick = buttons - 1;
            for (i, x) in e.iter().enumerate() { if r < *x { pick = i; break; } r -= x; }
            pick
        };
        let (k, to) = (s * 8 + b, press(s, b));
        let learned = memory[k] != Some(to);
        if learned { memory[k] = Some(to); known[b / 4] += 1.0; }
        tries[k] += 1.0;
        if let Seeks::Progress { window, by_area } = seeks {
            let q = &mut news[b * 4 + area(s, by_area)];
            q.push_back(learned);
            if q.len() > window { q.pop_front(); }
        }
        if seeks == Seeks::Falling {
            news[b * 4].push_back(learned);
            if news[b * 4].len() > 20 { news[b * 4].pop_front(); }
        }
        if step >= WARMUP { heat = (heat * 0.995).max(0.01); }
        s = to;
        if (step + 1) % MARK == 0 { out.push([known[0], known[1]]); }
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
    let p = |window, by_area| Seeks::Progress { window, by_area };
    let all = [("the familiar", Seeks::Familiar), ("nothing (random)", Seeks::Random), ("the new", Seeks::New), ("progress (main)", p(20, false)),
        ("progress, window 10", p(10, false)), ("progress, window 50", p(50, false)), ("progress, by quarter of the board", p(20, true)), ("surprises going down (added later)", Seeks::Falling)];
    println!("| Seeks | World known at 5,000 % | Gained in the 1,000 steps before the new ability | New ability known at 10,000 % | Old facts known at 10,000 % | Steps to know 90% |\n|---|---|---|---|---|---|");
    let pc = |x: f64| 100.0 * x / 256.0;
    let at = |step: usize| step / MARK - 1;
    let mut mains = vec![];
    for (name, s) in all {
        let v: Vec<_> = (0..worlds).map(|i| run(s, 70000 + i)).collect();
        let col = |f: &dyn Fn(&Vec<[f64; 2]>) -> f64| -> Vec<f64> { v.iter().map(f).collect() };
        let end = col(&|r| pc(r[at(PHASE)][0]));
        let (a, ae) = stat(&end);
        let (g, _) = stat(&col(&|r| pc(r[at(PHASE)][0] - r[at(PHASE - 1000)][0])));
        let (n, ne) = stat(&col(&|r| pc(r[at(2 * PHASE)][1])));
        let (o, _) = stat(&col(&|r| pc(r[at(2 * PHASE)][0])));
        let mut t: Vec<usize> = v.iter().map(|r| r.iter().take(at(PHASE) + 1).position(|x| pc(x[0]) >= 90.0).map_or(usize::MAX, |i| (i + 1) * MARK)).collect();
        t.sort();
        let mid = t[t.len() / 2];
        println!("| {name} | {a:.1} ±{ae:.1} | {g:.2} | {n:.1} ±{ne:.1} | {o:.1} | {} |", if mid == usize::MAX { "never (typical world)".into() } else { format!("{mid} (median)") });
        mains.push((name, end, v));
    }
    let diff = |a: usize, b: usize| { let (m, e) = stat(&mains[a].1.iter().zip(&mains[b].1).map(|(x, y)| x - y).collect::<Vec<_>>()); format!("{m:+.1} ±{e:.1}") };
    println!("\nProgress minus familiar at 5,000: {}. Progress minus random: {}.", diff(3, 0), diff(3, 1));
    println!("\nAverage facts known out of 512 (old, then old plus new)\n\n| Step | Familiar | Random | New | Progress | Surprises going down |\n|---|---|---|---|---|---|");
    for step in [100, 250, 500, 1000, 1500, 2000, 3000, 4000, 5000, 5250, 5500, 6000, 7000, 8000, 10000] {
        let c: Vec<String> = [0, 1, 2, 3, 7].into_iter().map(|i| format!("{:.0}", stat(&mains[i].2.iter().map(|r| r[at(step)][0] + r[at(step)][1]).collect::<Vec<_>>()).0)).collect();
        println!("| {step} | {} |", c.join(" | "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves_stop_at_walls() {
        assert_eq!(press(0, 0), 0); assert_eq!(press(0, 5), 2); assert_eq!(press(N - 2, 5), N - 1); assert_eq!(press(0, 6), 2 * N); assert_eq!(press(9, 3), 8);
    }
    #[test]
    fn nothing_new_is_known_before_the_ability_arrives() {
        let r = run(Seeks::Random, 1);
        assert_eq!(r[PHASE / MARK - 1][1], 0.0);
        assert!(r.iter().all(|x| x[0] <= 256.0 && x[1] <= 256.0) && r.last().unwrap()[1] > 0.0);
    }
}
