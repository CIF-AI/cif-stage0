//! A growing dot with a parent. Design and predictions: audit/PREDICTIONS-PARENT.md
//! Usage: cargo run --release --example parent -- tune|main|followup|corrected
//! `tune` only ever runs children WITHOUT a parent.
use rand::{rngs::StdRng, Rng, SeedableRng};

const N: usize = 8;
const AGE: usize = 3000; // three ages; the parent leaves after the second
const STEPS: usize = 3 * AGE;
const WARMUP: usize = 100;
const LONG_CHILDHOOD: f64 = 0.99912; // restlessness reaches its floor as the parent leaves
const STAGE0_COOLING: f64 = 0.995;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Parent { None, Steady(f64), Fading(f64), Watchful(f64) }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Senses { BestFirst, TouchOnly, SightOnly }

#[derive(Clone, Copy)]
struct Setup {
    parent: Parent,
    senses: Senses,
    clear_at_birth: bool,
    /// How fast its taste for the familiar changes with experience (0 = fixed for life).
    habit: f64,
    /// Does it also learn habits from presses the parent chose?
    habit_from_led: bool,
    /// Old memories weaken by this factor each time the same button is tried again (1 = never).
    fade: f64,
    cooling: f64,
    /// Follow-up only: wipe its sense of what is familiar when the parent leaves.
    fresh_start: bool,
    /// Follow-up only: also wipe what it remembers by sight when the parent leaves.
    drop_old_sights: bool,
    /// Correction found after the main run: in the original worlds the buttons of age 3 can
    /// match age 1 (one world in three). When true, all three ages differ.
    all_ages_differ: bool,
}

/// What each button does on each square: direction 0-3, before walls.
struct World { turn: usize, odd: Vec<usize> }
impl World {
    fn new(old_turn: Option<usize>, rng: &mut StdRng) -> Self {
        let turn = match old_turn { None => rng.gen_range(0..4), Some(t) => (t + rng.gen_range(1..4)) % 4 };
        // Three squares in ten behave oddly. Only sight can tell which.
        let odd = (0..N * N).map(|_| if rng.gen_bool(0.3) { rng.gen_range(1..4) } else { 0 }).collect();
        World { turn, odd }
    }
    /// (new square, outcome): outcome 4 = bumped into a wall.
    fn press(&self, s: usize, b: usize) -> (usize, usize) {
        let (r, c, d) = (s / N, s % N, (b + self.turn + self.odd[s]) % 4);
        match d {
            0 if r > 0 => (s - N, 0), 1 if c + 1 < N => (s + 1, 1),
            2 if r + 1 < N => (s + N, 2), 3 if c > 0 => (s - 1, 3),
            _ => (s, 4),
        }
    }
}
/// The strong sense: which walls it can feel. It cannot tell inner squares apart.
fn touch(s: usize) -> usize {
    let (r, c) = (s / N, s % N);
    (r == 0) as usize + 2 * (c + 1 == N) as usize + 4 * (r + 1 == N) as usize + 8 * (c == 0) as usize
}

struct Memory(Vec<[f64; 5]>);
impl Memory {
    fn new(k: usize) -> Self { Memory(vec![[0.0; 5]; k * 4]) }
    fn guess(&self, k: usize, b: usize) -> Option<usize> {
        let m = &self.0[k * 4 + b];
        let i = (0..5).max_by(|&i, &j| m[i].total_cmp(&m[j])).unwrap();
        (m[i] > 0.0).then_some(i)
    }
    fn store(&mut self, k: usize, b: usize, o: usize, fade: f64) {
        let m = &mut self.0[k * 4 + b];
        for x in m.iter_mut() { *x *= fade; }
        m[o] += 1.0;
    }
}

struct Child { touch: Memory, sight: Memory, trust: [f64; 2], tries: Vec<f64>, taste: f64, usual: f64, heat: f64 }
impl Child {
    /// Leads with whichever sense has been right more often lately.
    fn guess(&self, how: Senses, felt: usize, seen: usize, b: usize) -> Option<usize> {
        let (t, s) = (self.touch.guess(felt, b), self.sight.guess(seen, b));
        match how {
            Senses::TouchOnly => t,
            Senses::SightOnly => s,
            Senses::BestFirst => if s.is_some() && self.trust[1] > self.trust[0] { s } else { t.or(s) },
        }
    }
    fn liking(&self, seen: usize) -> ([f64; 4], [f64; 4]) {
        let f: [f64; 4] = std::array::from_fn(|b| (self.tries[seen * 4 + b] + 1.0).ln());
        let s = f.map(|x| self.taste * x / self.heat);
        let mx = s.iter().cloned().fold(f64::MIN, f64::max);
        let e = s.map(|x| (x - mx).exp());
        let z: f64 = e.iter().sum();
        (f, e.map(|x| x / z))
    }
    fn exam(&self, w: &World, how: Senses) -> f64 {
        let ok = (0..N * N * 4).filter(|i| self.guess(how, touch(i / 4), i / 4, i % 4) == Some(w.press(i / 4, i % 4).1)).count();
        100.0 * ok as f64 / (N * N * 4) as f64
    }
}

const COLS: usize = 7;
/// exam at step 500, end of age 1, 2, 3; recent score at the end; taste at the end; share of presses led by the parent
fn run(c: Setup, seed: u64) -> [f64; COLS] {
    let mut wr = StdRng::seed_from_u64(seed ^ 0x5eed_0000); // same worlds for every setup
    let mut rng = StdRng::seed_from_u64(seed);
    let mut w = World::new(None, &mut wr);
    let mut turns = vec![w.turn];
    let mut k = Child { touch: Memory::new(16), sight: Memory::new(N * N), trust: [0.0; 2], tries: vec![0.0; N * N * 4], taste: 1.0, usual: 0.0, heat: 2.0 };
    let mut tally = vec![0u32; N * N * 4]; // the parent's own count, for this age
    let mut trail = std::collections::VecDeque::new();
    let mut s = (N / 2) * N + N / 2;
    let mut out = [0.0; COLS];
    for step in 0..STEPS {
        if step > 0 && step % AGE == 0 {
            w = World::new(Some(w.turn), &mut wr); tally.fill(0);
            while c.all_ages_differ && turns.contains(&w.turn) { w.turn = (w.turn + 1) % 4; }
            turns.push(w.turn);
            if c.fresh_start && step == 2 * AGE { k.tries.fill(0.0); }
            if c.drop_old_sights && step == 2 * AGE { k.sight = Memory::new(N * N); } }
        let clear = if c.clear_at_birth { 1.0 } else { (0.2 + 0.8 * step as f64 / AGE as f64).min(1.0) };
        let seen = if rng.gen::<f64>() < clear { s } else { rng.gen_range(0..N * N) };
        let felt = touch(s);

        let home = step < 2 * AGE;
        let help = if !home { 0.0 } else { match c.parent {
            Parent::None => 0.0,
            Parent::Steady(h) => h,
            Parent::Fading(h) => h * (1.0 - step as f64 / (2 * AGE) as f64),
            Parent::Watchful(h) => {
                let mut v: Vec<usize> = trail.iter().cloned().collect(); v.sort_unstable(); v.dedup();
                if step >= WARMUP && v.len() < 50 { h } else { 0.0 }
            }
        }};
        let led = rng.gen::<f64>() < help;
        let (f, p) = k.liking(seen);
        let b = if led {
            // The parent's routine: the button least tried on this square, at this age.
            let least = (0..4).map(|b| tally[s * 4 + b]).min().unwrap();
            let o: Vec<usize> = (0..4).filter(|&b| tally[s * 4 + b] == least).collect();
            o[rng.gen_range(0..o.len())]
        } else if step < WARMUP { rng.gen_range(0..4) } else {
            let mut r = rng.gen::<f64>();
            let mut pick = 3;
            for (i, x) in p.iter().enumerate() { if r < *x { pick = i; break; } r -= x; }
            pick
        };
        let (to, got) = w.press(s, b);
        let before = k.guess(c.senses, felt, seen, b) == Some(got);
        for (i, g) in [k.touch.guess(felt, b), k.sight.guess(seen, b)].into_iter().enumerate() {
            if let Some(g) = g { k.trust[i] += 0.02 * ((g == got) as u8 as f64 - k.trust[i]); }
        }
        k.touch.store(felt, b, got, c.fade);
        k.sight.store(seen, b, got, c.fade);
        k.tries[seen * 4 + b] += 1.0;
        // Habit: if a press taught it something, lean towards presses like that one.
        if step >= WARMUP && c.habit > 0.0 && (!led || c.habit_from_led) {
            let news = (!before && k.guess(c.senses, felt, seen, b) == Some(got)) as u8 as f64;
            let mean: f64 = f.iter().zip(&p).map(|(a, b)| a * b).sum();
            k.taste = (k.taste + c.habit * (news - k.usual) * (f[b] - mean)).clamp(-1.0, 1.0);
            k.usual += 0.01 * (news - k.usual);
        }
        if step >= WARMUP { k.heat = (k.heat * c.cooling).max(0.01); }
        tally[s * 4 + b] += 1;
        trail.push_back(s * 4 + b); if trail.len() > 100 { trail.pop_front(); }
        out[6] += led as u8 as f64 * 100.0 / (2 * AGE) as f64;
        if step >= STEPS - 100 { out[4] += before as u8 as f64; }
        s = to;
        match step + 1 { 500 => out[0] = k.exam(&w, c.senses), x if x % AGE == 0 => out[x / AGE] = k.exam(&w, c.senses), _ => {} }
    }
    out[5] = k.taste;
    out
}

fn runs(c: Setup, first: u64, seeds: u64) -> Vec<[f64; COLS]> { (first..first + seeds).map(|s| run(c, s)).collect() }
fn stat(v: impl Iterator<Item = f64> + Clone) -> (f64, f64) {
    let n = v.clone().count() as f64;
    let m = v.clone().sum::<f64>() / n;
    (m, 1.96 * (v.map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt())
}
fn row(name: &str, v: &[[f64; COLS]]) {
    let m: Vec<(f64, f64)> = (0..COLS).map(|i| stat(v.iter().map(move |x| x[i]))).collect();
    println!("| {name} | {:.1} | {:.1} | {:.1} | {:.1} ±{:.1} | {:.0} | {:+.2} | {:.0} |", m[0].0, m[1].0, m[2].0, m[3].0, m[3].1, m[4].0, m[5].0, m[6].0);
}
const HEAD: &str = "| Run | Step 500 | End age 1 | End age 2 | End age 3 (alone) | Recent score | Taste (+1 familiar, -1 new) | % led |\n|---|---|---|---|---|---|---|---|";
/// Chosen by `tune`, children without a parent only. See the predictions file for the rule.
const HABIT: f64 = 0.03;

fn main() {
    let base = Setup { parent: Parent::None, senses: Senses::BestFirst, clear_at_birth: false, habit: HABIT, habit_from_led: false, fade: 0.9, cooling: LONG_CHILDHOOD, fresh_start: false, drop_old_sights: false, all_ages_differ: false };
    println!("{HEAD}");
    if std::env::args().nth(1).as_deref() == Some("followup") {
        // Not predicted: run after seeing the main results, to find out why parents did harm.
        for (hn, habit) in [("habit 0.03", HABIT), ("taste fixed for life", 0.0)] {
            for (pn, parent) in [("no parent", Parent::None), ("fading", Parent::Fading(0.5)), ("steady", Parent::Steady(0.5)), ("watchful", Parent::Watchful(0.5))] {
                row(&format!("{hn}, {pn}, familiarity wiped when the parent leaves"), &runs(Setup { parent, habit, fresh_start: true, ..base }, 20000, 200));
                row(&format!("{hn}, {pn}, old sights wiped when the parent leaves"), &runs(Setup { parent, habit, drop_old_sights: true, ..base }, 20000, 200));
            }
        }
        for (pn, parent) in [("no parent", Parent::None), ("steady", Parent::Steady(0.5))] {
            row(&format!("sight only, {pn}"), &runs(Setup { parent, senses: Senses::SightOnly, ..base }, 20000, 200));
            row(&format!("sight only, taste fixed for life, {pn}"), &runs(Setup { parent, habit: 0.0, senses: Senses::SightOnly, ..base }, 20000, 200));
        }
        return;
    }
    let corrected = std::env::args().nth(1).as_deref() == Some("corrected");
    let base = Setup { all_ages_differ: corrected, ..base };
    if !corrected && std::env::args().nth(1).as_deref() != Some("main") {
        for (cn, cooling) in [("long childhood", LONG_CHILDHOOD), ("Stage 0 cooling", STAGE0_COOLING)] {
            for habit in [0.0, 0.003, 0.01, 0.03, 0.1, 0.3] {
                row(&format!("no parent, {cn}, habit {habit}"), &runs(Setup { habit, cooling, ..base }, 100, 40));
            }
        }
        return;
    }
    // Optional: first seed and number of worlds, to check whether 200 was enough.
    let num = |i: usize, d: u64| std::env::args().nth(i).and_then(|x| x.parse().ok()).unwrap_or(d);
    let (first, worlds) = (num(2, 20000), num(3, 200));
    let parents = [("no parent", Parent::None), ("fading", Parent::Fading(0.5)), ("steady", Parent::Steady(0.5)), ("steady, same total help as fading", Parent::Steady(0.25)), ("watchful", Parent::Watchful(0.5))];
    let block = |title: &str, c: Setup| {
        let all: Vec<_> = parents.iter().map(|&(n, parent)| { let v = runs(Setup { parent, ..c }, first, worlds); row(&format!("{title}: {n}"), &v); v }).collect();
        let d = |a: usize, b: usize, i: usize| { let (m, e) = stat(all[a].iter().zip(&all[b]).map(|(x, y)| x[i] - y[i])); format!("{m:+.1} ±{e:.1}") };
        format!("| {title} | {} | {} | {} | {} | {} |", d(1, 0, 3), d(1, 2, 3), d(1, 3, 3), d(4, 1, 3), d(2, 1, 2))
    };
    let mut gaps = vec![block("main", base), block("taste fixed for life", Setup { habit: 0.0, ..base })];
    gaps.push(block("also learns habits from led presses", Setup { habit_from_led: true, ..base }));
    gaps.push(block("Stage 0 cooling", Setup { cooling: STAGE0_COOLING, ..base }));
    for h in [0.01, 0.1, 0.3] { gaps.push(block(&format!("habit {h}"), Setup { habit: h, ..base })); }
    let f = Setup { parent: Parent::Fading(0.5), ..base };
    for (n, c) in [
        ("senses: best first, sight grows (fading parent)", f),
        ("senses: touch only", Setup { senses: Senses::TouchOnly, ..f }),
        ("senses: sight only", Setup { senses: Senses::SightOnly, ..f }),
        ("senses: clear sight at birth", Setup { clear_at_birth: true, ..f }),
        ("old memories never weaken", Setup { fade: 1.0, ..f }),
    ] { row(n, &runs(c, first, worlds)); }
    println!("\nPaired differences in the exam, same worlds (points, 95% interval)\n\n| Block | Fading - none, alone | Fading - steady, alone | Fading - same total steady, alone | Watchful - fading, alone | Steady - fading, end of age 2 |\n|---|---|---|---|---|---|");
    for g in gaps { println!("{g}"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn world_is_sound() {
        let mut r = StdRng::seed_from_u64(1);
        let a = World::new(None, &mut r);
        let b = World::new(Some(a.turn), &mut r);
        assert_ne!(a.turn, b.turn);
        for s in 0..N * N { for k in 0..4 {
            let (to, o) = a.press(s, k);
            assert!(to < N * N && (o == 4) == (to == s));
            let apart = (to / N).abs_diff(s / N) + (to % N).abs_diff(s % N);
            assert_eq!(apart, (o != 4) as usize);
        }}
    }
    #[test]
    fn full_memory_passes_exam_and_empty_fails() {
        let w = World::new(None, &mut StdRng::seed_from_u64(2));
        let mut k = Child { touch: Memory::new(16), sight: Memory::new(N * N), trust: [0.0, 1.0], tries: vec![0.0; N * N * 4], taste: 1.0, usual: 0.0, heat: 2.0 };
        assert_eq!(k.exam(&w, Senses::BestFirst), 0.0);
        for s in 0..N * N { for b in 0..4 { k.sight.store(s, b, w.press(s, b).1, 0.9); } }
        assert_eq!(k.exam(&w, Senses::BestFirst), 100.0);
    }
    #[test]
    fn parent_is_gone_in_age_three_and_help_totals_match() {
        let b = Setup { parent: Parent::Fading(0.5), senses: Senses::BestFirst, clear_at_birth: false, habit: 0.01, habit_from_led: false, fade: 0.9, cooling: LONG_CHILDHOOD, fresh_start: false, drop_old_sights: false, all_ages_differ: false };
        let led = |p| run(Setup { parent: p, ..b }, 3)[6];
        assert!((led(Parent::Fading(0.5)) - 25.0).abs() < 3.0);
        assert!((led(Parent::Steady(0.25)) - 25.0).abs() < 3.0);
        assert_eq!(led(Parent::None), 0.0);
    }
}
