//! A world where one quarter shows random static that can never be learned.
//! Design and predictions: audit/PREDICTIONS-NOISE.md
//! Usage: cargo run --release --example noise -- [worlds]
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::collections::VecDeque;

const N: usize = 8;
const STEPS: usize = 5000;
const WARMUP: usize = 100;
const MARK: usize = 50;

#[derive(Clone, Copy, PartialEq)]
enum Seeks { Random, New, Surprise, Progress { window: usize }, RecentByButton }

fn press(s: usize, b: usize) -> usize {
    let (r, c) = (s / N, s % N);
    match b { 0 => r.saturating_sub(1) * N + c, 1 => r * N + (c + 1).min(N - 1), 2 => (r + 1).min(N - 1) * N + c, _ => r * N + c.saturating_sub(1) }
}
fn quarter(s: usize) -> usize { (s / N) / (N / 2) * 2 + (s % N) / (N / 2) }
fn is_static(s: usize) -> bool { quarter(s) == 0 }
/// How far surprises have fallen: older half minus recent half. Zero until the window is full.
fn falling(q: &VecDeque<bool>, window: usize) -> f64 {
    if q.len() < window { return 0.0; }
    let h = window / 2;
    let count = |a: usize, b: usize| q.iter().skip(a).take(b - a).filter(|x| **x).count() as f64;
    ((count(0, h) - count(h, window)) / h as f64).max(0.0)
}

/// Every MARK steps: learnable facts known (of 192), and steps spent in the static so far.
fn run(seeks: Seeks, pictures: usize, seed: u64) -> Vec<[f64; 2]> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut memory: Vec<Option<usize>> = vec![None; N * N * 4];
    let mut tries = vec![0f64; N * N * 4];
    let mut surprised = vec![true; N * N * 4]; // an untried press counts as surprising
    let mut by_quarter: Vec<VecDeque<bool>> = vec![VecDeque::new(); 4];
    let mut by_button = by_quarter.clone();
    let window = if let Seeks::Progress { window } = seeks { window } else { 20 };
    let (mut s, mut heat, mut known, mut inside) = (N / 2 * N + N / 2, 2.0f64, 0f64, 0f64);
    let mut out = vec![];
    for step in 0..STEPS {
        let b = if step < WARMUP || seeks == Seeks::Random { rng.gen_range(0..4) } else {
            let here = |s: usize, b: usize| match seeks {
                Seeks::New => -(tries[s * 4 + b] + 1.0).ln(),
                Seeks::Surprise => surprised[s * 4 + b] as u8 as f64,
                Seeks::Progress { .. } => falling(&by_quarter[quarter(s)], window),
                Seeks::RecentByButton => { let q = &by_button[b]; q.iter().filter(|x| **x).count() as f64 / q.len().max(1) as f64 }
                Seeks::Random => 0.0,
            };
            let want: Vec<f64> = (0..4).map(|b| {
                let to = press(s, b);
                // Look ahead only through presses it has tried. An untried one promises the most for New and Surprise.
                let ahead = if tries[s * 4 + b] > 0.0 { (0..4).map(|x| here(to, x)).fold(f64::MIN, f64::max) }
                    else if seeks == Seeks::Surprise { 1.0 } else { 0.0 };
                (here(s, b) + ahead) / heat
            }).collect();
            let mx = want.iter().cloned().fold(f64::MIN, f64::max);
            let e: Vec<f64> = want.iter().map(|x| (x - mx).exp()).collect();
            let mut r = rng.gen::<f64>() * e.iter().sum::<f64>();
            let mut pick = 3;
            for (i, x) in e.iter().enumerate() { if r < *x { pick = i; break; } r -= x; }
            pick
        };
        let k = s * 4 + b;
        let shown = if is_static(s) { rng.gen_range(0..pictures) } else { k };
        let surprise = memory[k] != Some(shown);
        memory[k] = Some(shown);
        surprised[k] = surprise;
        tries[k] += 1.0;
        if is_static(s) { inside += 1.0 } else if surprise { known += 1.0 }
        for q in [&mut by_quarter[quarter(s)], &mut by_button[b]] { q.push_back(surprise); if q.len() > window { q.pop_front(); } }
        if step >= WARMUP { heat = (heat * 0.995).max(0.01); }
        s = press(s, b);
        if (step + 1) % MARK == 0 { out.push([known, inside]); }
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
    let p = |window| Seeks::Progress { window };
    let all = [("random", Seeks::Random, 1000), ("new (least tried)", Seeks::New, 1000), ("surprise", Seeks::Surprise, 1000), ("progress", p(20), 1000),
        ("recent surprises, by button (the old score)", Seeks::RecentByButton, 1000), ("progress, window 10", p(10), 1000), ("progress, window 50", p(50), 1000),
        ("surprise, static with 2 pictures", Seeks::Surprise, 2), ("progress, static with 2 pictures", p(20), 2)];
    let at = |step: usize| step / MARK - 1;
    let pc = |x: f64| 100.0 * x / 192.0;
    println!("| Dot | Learnable world known at 1,000 % | At 5,000 % | First 1,000 steps in the static % | All 5,000 % | Steps to know 90% (median) |\n|---|---|---|---|---|---|");
    let mut keep = vec![];
    for (name, s, pictures) in all {
        let v: Vec<_> = (0..worlds).map(|i| run(s, pictures, 80000 + i)).collect();
        let col = |f: &dyn Fn(&Vec<[f64; 2]>) -> f64| -> Vec<f64> { v.iter().map(f).collect() };
        let k1 = col(&|r| pc(r[at(1000)][0]));
        let ((a, ae), (z, ze)) = (stat(&k1), stat(&col(&|r| pc(r[at(STEPS)][0]))));
        let ((i, ie), (j, je)) = (stat(&col(&|r| r[at(1000)][1] / 10.0)), stat(&col(&|r| r[at(STEPS)][1] / 50.0)));
        let mut t: Vec<usize> = v.iter().map(|r| r.iter().position(|x| pc(x[0]) >= 90.0).map_or(usize::MAX, |i| (i + 1) * MARK)).collect();
        t.sort();
        let mid = t[t.len() / 2];
        println!("| {name} | {a:.1} ±{ae:.1} | {z:.1} ±{ze:.1} | {i:.1} ±{ie:.1} | {j:.1} ±{je:.1} | {} |", if mid == usize::MAX { "never".into() } else { mid.to_string() });
        keep.push((name, k1, v));
    }
    println!("\nPaired differences at step 1,000, in points\n");
    for (a, b) in [(1, 3), (0, 3), (0, 1), (0, 2), (1, 2), (3, 2)] {
        let (m, e) = stat(&keep[a].1.iter().zip(&keep[b].1).map(|(x, y)| x - y).collect::<Vec<_>>());
        println!("- {} minus {}: {m:+.2} ±{e:.2}", keep[a].0, keep[b].0);
    }
    println!("\nLearnable facts known, out of 192\n\n| Step | Random | New | Surprise | Progress |\n|---|---|---|---|---|");
    for step in [100, 250, 500, 750, 1000, 1500, 2000, 3000, 5000] {
        let c: Vec<String> = (0..4).map(|i| format!("{:.0}", stat(&keep[i].2.iter().map(|r| r[at(step)][0]).collect::<Vec<_>>()).0)).collect();
        println!("| {step} | {} |", c.join(" | "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_quarter_is_static_and_the_start_is_not() {
        assert_eq!((0..N * N).filter(|s| is_static(*s)).count() * 4, 64);
        assert!(!is_static(N / 2 * N + N / 2));
    }
    #[test]
    fn steady_surprise_is_not_progress_but_falling_surprise_is() {
        let q = |f: fn(usize) -> bool| (0..20).map(f).collect::<VecDeque<_>>();
        assert_eq!(falling(&q(|_| true), 20), 0.0);
        assert_eq!(falling(&q(|i| i < 10), 20), 1.0);
        assert_eq!(falling(&q(|i| i >= 10), 20), 0.0);
    }
}
