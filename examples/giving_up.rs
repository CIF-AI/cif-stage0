//! Another way, with a child who tries less after failing, and a parent who can give small wins.
//! Design and predictions: audit/PREDICTIONS-GIVING-UP.md
//! Usage: cargo run --release --example giving_up -- [worlds] [after]
//! `after` runs the follow-up written after the main results were seen: how early is early enough?
use rand::{rngs::StdRng, seq::SliceRandom, Rng, SeedableRng};
use std::collections::VecDeque;

const N: usize = 8;
const STEPS: usize = 20_000;
const MAIN: usize = 8_000;
const WARMUP: usize = 100;
const MARK: usize = 100;
/// Usual tries before a working way shows anything, and tries from there to mastery. Quick, slow.
const SILENT: [f64; 2] = [20.0, 150.0];
const CLIMB: [f64; 2] = [40.0, 150.0];

/// When to change the way a skill is practised.
#[derive(Clone, Copy)]
struct Rule(f64);
#[derive(Clone, Copy, PartialEq)]
enum Wins { None, Before, After, Under { sure: f64, goes_to_it: bool } }
/// What failing costs, whether a new way brings fresh hope, and how much practice is kept.
#[derive(Clone, Copy)]
struct Nature { cost: f64, hope: f64, kept: f64 }
const STOPPED: f64 = 0.05;

fn press(s: usize, b: usize) -> usize {
    let (r, c) = (s / N, s % N);
    match b { 0 => r.saturating_sub(1) * N + c, 1 => r * N + (c + 1).min(N - 1), 2 => (r + 1).min(N - 1) * N + c, _ => r * N + c.saturating_sub(1) }
}
fn tile(s: usize) -> usize { s / N / 2 * 4 + s % N / 2 }
fn share(q: &VecDeque<bool>, from: usize, to: usize) -> f64 { q.iter().skip(from).take(to - from).filter(|x| **x).count() as f64 / (to - from).max(1) as f64 }
/// Should the way change now? `right` is the share right in the last 20 tries at this way.
fn change(rule: Rule, slow: usize, tries: f64, right: f64) -> bool {
    tries >= rule.0 * SILENT[slow] && right < 0.15
}

struct Skill { slow: usize, silent: [Option<f64>; 3], done: [f64; 3], way: usize, tries: f64, best: f64, sure: f64, stopped: bool, helping: bool, here: VecDeque<bool>, all: VecDeque<bool> }
impl Skill {
    fn new(slow: usize, rng: &mut StdRng) -> Self {
        let silent = loop {
            let w: [Option<f64>; 3] = std::array::from_fn(|_| { let (works, x) = (rng.gen_bool(0.5), rng.gen_range(0.7..1.3)); works.then_some(x * SILENT[slow]) });
            if w.iter().any(|x| x.is_some()) { break w; }
        };
        Skill { slow, silent, done: [0.0; 3], way: 0, tries: 0.0, best: 0.0, sure: 1.0, stopped: false, helping: false, here: VecDeque::new(), all: VecDeque::new() }
    }
    fn level(&self) -> f64 { self.silent[self.way].map_or(0.0, |q| ((self.done[self.way] - q) / CLIMB[self.slow]).clamp(0.0, 1.0)) }
    fn cheer(&mut self) { self.sure += 0.2 * (1.0 - self.sure); }
    /// Does the parent give a small win now?
    fn small_win(&mut self, wins: Wins) -> bool {
        if self.sure < (if let Wins::Under { sure, .. } = wins { sure } else { STOPPED }) { self.helping = true; }
        if self.sure >= 0.5 { self.helping = false; }
        let give = self.best < 1.0 && match wins { Wins::None => false, Wins::Before => self.sure < 0.5, Wins::After | Wins::Under { .. } => self.helping };
        if give { self.cheer(); }
        give
    }
    /// One try. Returns true if the way changed afterwards.
    fn practise(&mut self, rule: Rule, n: Nature, rng: &mut StdRng) -> bool {
        let right = rng.gen::<f64>() < if self.best >= 1.0 { 1.0 } else { self.level() };
        self.done[self.way] += 1.0;
        self.tries += 1.0;
        self.best = self.best.max(self.level());
        if right { self.cheer() } else { self.sure *= 1.0 - n.cost; }
        if self.sure < STOPPED && self.best < 1.0 { self.stopped = true; }
        self.here.push_back(right); if self.here.len() > 20 { self.here.pop_front(); }
        self.all.push_back(!right); if self.all.len() > 100 { self.all.pop_front(); }
        let go = self.best < 1.0 && change(rule, self.slow, self.tries, share(&self.here, 0, self.here.len()));
        if go { self.done[self.way] *= n.kept; self.sure += n.hope * (1.0 - self.sure); self.way = (self.way + 1) % 3; self.tries = 0.0; self.here.clear(); }
        go
    }
}

/// Every MARK steps: average skill at quick and slow skills, and small wins so far.
/// Then: skills where the child all but stopped before mastery, and how many of those it mastered.
fn run(rule: Rule, wins: Wins, n: Nature, seed: u64) -> (Vec<[f64; 3]>, [f64; 2]) {
    let mut world = StdRng::seed_from_u64(seed); // the same world for every child
    let mut rng = StdRng::seed_from_u64(seed ^ 0x5eed);
    let mut kinds: Vec<usize> = (0..16).map(|i| i / 8).collect();
    kinds.shuffle(&mut world);
    let mut skills: Vec<Skill> = kinds.iter().map(|k| Skill::new(*k, &mut world)).collect();
    let (mut better, mut surprise) = ([0f64; 16], [1f64; 16]);
    let mut felt: VecDeque<f64> = VecDeque::new();
    let (mut s, mut heat, mut spell, mut given) = (N / 2 * N + N / 2, 2.0f64, 0usize, 0f64);
    let mut out = vec![];
    for step in 0..STEPS {
        if spell > 0 { spell -= 1; if spell == 0 { felt.clear(); } }
        else if step >= WARMUP && felt.len() == 100 && felt.iter().sum::<f64>() < 5.0 { spell = 50; }
        let b = if step < WARMUP { rng.gen_range(0..4) } else {
            let want: [f64; 4] = std::array::from_fn(|b| { let t = tile(press(s, b)); skills[t].sure * (if spell > 0 { surprise[t] } else { better[t] }) / heat });
            let mx = want.iter().cloned().fold(f64::MIN, f64::max);
            let e = want.map(|x| (x - mx).exp());
            let mut r = rng.gen::<f64>() * e.iter().sum::<f64>();
            let mut pick = 3;
            for (i, x) in e.iter().enumerate() { if r < *x { pick = i; break; } r -= x; }
            pick
        };
        let t = tile(s);
        // A parent who goes to the dropped skill spends the step there, wherever the child is.
        let dropped = if let Wins::Under { goes_to_it: true, .. } = wins { (0..16).find(|i| skills[*i].small_win(wins)) } else { None };
        if dropped.is_some() { given += 1.0; } else if skills[t].small_win(wins) { given += 1.0; } else if rng.gen::<f64>() < skills[t].sure { skills[t].practise(rule, n, &mut rng); }
        let (q, len) = (&skills[t].all, skills[t].all.len());
        better[t] = if len < 20 { 0.0 } else { (share(q, 0, len / 2) - share(q, len / 2, len)).max(0.0) };
        if len > 0 { surprise[t] = share(q, len.saturating_sub(20), len); }
        if spell == 0 { felt.push_back(better[t]); if felt.len() > 100 { felt.pop_front(); } }
        if step >= WARMUP { heat = (heat * 0.995).max(0.01); }
        s = press(s, b);
        if (step + 1) % MARK == 0 {
            let mut o = [0.0, 0.0, given];
            for k in &skills { o[k.slow] += k.best / 8.0; }
            out.push(o);
        }
    }
    let stopped = skills.iter().filter(|k| k.stopped);
    let end = [stopped.clone().count() as f64, stopped.filter(|k| k.best >= 1.0).count() as f64];
    (out, end)
}

fn stat(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    (m, 1.96 * (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt())
}

fn main() {
    let worlds: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(1000);
    if std::env::args().nth(2).is_some() { return after(worlds); }
    let parents = [("with her", Rule(1.5)), ("impatient", Rule(0.5)), ("waits too long", Rule(5.0))];
    let main = Nature { cost: 0.01, hope: 0.0, kept: 0.5 };
    let sets = [("Main", main), ("Failing costs 0.5%", Nature { cost: 0.005, ..main }), ("Failing costs 2%", Nature { cost: 0.02, ..main }),
        ("A new way restores half the lost confidence", Nature { hope: 0.5, ..main }), ("All practice kept", Nature { kept: 1.0, ..main })];
    let mean = |x: &[f64; 3]| 50.0 * (x[0] + x[1]);
    for (title, nature) in sets {
        let mut kids = vec![];
        if title == "Main" { for (p, r) in parents { kids.push((format!("{p}, can't be discouraged"), r, Wins::None, Nature { cost: 0.0, ..nature })); } }
        for (w, wins) in [("no small wins", Wins::None), ("small wins before", Wins::Before), ("small wins after", Wins::After)] {
            for (p, r) in parents { kids.push((format!("{p}, {w}"), r, wins, nature)); }
        }
        let runs: Vec<Vec<_>> = std::thread::scope(|sc| {
            let h: Vec<_> = kids.iter().map(|(_, r, w, n)| sc.spawn(move || (0..worlds).map(|i| run(*r, *w, *n, 110_000 + i)).collect())).collect();
            h.into_iter().map(|x| x.join().unwrap()).collect()
        });
        println!("\n### {title}\n\n| Child | Skill at 8,000 % | At 20,000 % | Quick | Slow | Small wins given | Skills it all but stopped trying, of 16 | Of those, mastered in the end % |\n|---|---|---|---|---|---|---|---|");
        let end = |i: usize| -> Vec<f64> { runs[i].iter().map(|r| mean(r.0.last().unwrap())).collect() };
        for (i, k) in kids.iter().enumerate() {
            let show = |v: Vec<f64>| { let (m, e) = stat(&v); format!("{m:.1} ±{e:.1}") };
            let last = |j: usize, x: f64| stat(&runs[i].iter().map(|r| x * r.0.last().unwrap()[j]).collect::<Vec<_>>()).0;
            let (st, ma) = runs[i].iter().fold((0.0, 0.0), |a, r| (a.0 + r.1[0], a.1 + r.1[1]));
            println!("| {} | {} | {} | {:.1} | {:.1} | {:.0} | {:.1} | {} |", k.0, show(runs[i].iter().map(|r| mean(&r.0[MAIN / MARK - 1])).collect()), show(end(i)), last(0, 100.0), last(1, 100.0), last(2, 1.0),
                st / worlds as f64, if st > 0.0 { format!("{:.1}", 100.0 * ma / st) } else { "none stopped".into() });
        }
        let o = if title == "Main" { 3 } else { 0 };
        let d = |a: usize, b: usize| { let (m, e) = stat(&end(a).iter().zip(end(b)).map(|(x, y)| x - y).collect::<Vec<_>>()); format!("{m:+.1} ±{e:.1}") };
        println!("\nAt step 20,000, in points: B2, her before minus her with none {}. B3, her before minus her after {}. C3, her after minus her with none {}. C2, impatient minus waits too long, no small wins {}.", d(o + 3, o), d(o + 3, o + 6), d(o + 6, o), d(o + 1, o + 2));
        if o > 0 { println!("C1, waits too long, discouraged minus can't be discouraged {}.", d(o + 2, 2)); }
    }
}

/// Written after the main results. Small wins start when confidence falls under a level, and stop at 50%.
fn after(worlds: u64) {
    println!("| Small wins start when confidence is under | Parent goes to the dropped skill | Skill at 8,000 % | At 20,000 % | Small wins given |\n|---|---|---|---|---|");
    let nature = Nature { cost: 0.01, hope: 0.0, kept: 0.5 };
    let cases: Vec<(f64, bool)> = [0.05, 0.1, 0.2, 0.3, 0.4, 0.5].iter().flat_map(|x| [(*x, false), (*x, true)]).collect();
    let rows: Vec<String> = std::thread::scope(|sc| {
        let h: Vec<_> = cases.iter().map(|(sure, go)| sc.spawn(move || {
            let v: Vec<_> = (0..worlds).map(|i| run(Rule(1.5), Wins::Under { sure: *sure, goes_to_it: *go }, nature, 115_000 + i).0).collect();
            let at = |step: usize| { let (m, e) = stat(&v.iter().map(|r| 50.0 * (r[step / MARK - 1][0] + r[step / MARK - 1][1])).collect::<Vec<_>>()); format!("{m:.1} ±{e:.1}") };
            format!("| {:.0}% | {} | {} | {} | {:.0} |", 100.0 * sure, if *go { "yes" } else { "no" }, at(MAIN), at(STEPS), stat(&v.iter().map(|r| r.last().unwrap()[2]).collect::<Vec<_>>()).0)
        })).collect();
        h.into_iter().map(|x| x.join().unwrap()).collect()
    });
    println!("{}", rows.join("\n"));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn skill() -> Skill { Skill::new(1, &mut StdRng::seed_from_u64(1)) }
    #[test]
    fn failing_wears_confidence_down_but_never_to_zero() {
        let (mut k, mut rng) = (skill(), StdRng::seed_from_u64(2));
        k.silent = [None; 3];
        for _ in 0..400 { k.practise(Rule(5.0), Nature { cost: 0.01, hope: 0.0, kept: 0.5 }, &mut rng); }
        assert!(k.sure > 0.0 && k.sure < STOPPED && k.stopped);
    }
    #[test]
    fn small_wins_come_when_they_should() {
        let mut k = skill();
        k.sure = 0.3;
        assert!(!k.small_win(Wins::None) && !k.small_win(Wins::After) && k.small_win(Wins::Before) && k.sure > 0.3);
        k.sure = 0.04;
        let mut n = 0;
        while k.small_win(Wins::After) { n += 1; }
        assert!(k.sure >= 0.5 && n == 3);
    }
}
