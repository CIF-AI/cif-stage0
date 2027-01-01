//! Skills with more than one way in, and parents who differ in when they try another way.
//! Design and predictions: audit/PREDICTIONS-ANOTHER-WAY.md
//! Usage: cargo run --release --example another_way -- [worlds] [after]
//! `after` runs the follow-up written after the main results were seen: a range of patience and of practice kept.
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
enum Rule { Never, After(f64), TimesUsual(f64), Timer(f64) }

fn press(s: usize, b: usize) -> usize {
    let (r, c) = (s / N, s % N);
    match b { 0 => r.saturating_sub(1) * N + c, 1 => r * N + (c + 1).min(N - 1), 2 => (r + 1).min(N - 1) * N + c, _ => r * N + c.saturating_sub(1) }
}
fn tile(s: usize) -> usize { s / N / 2 * 4 + s % N / 2 }
fn share(q: &VecDeque<bool>, from: usize, to: usize) -> f64 { q.iter().skip(from).take(to - from).filter(|x| **x).count() as f64 / (to - from).max(1) as f64 }
/// Should the way change now? `right` is the share right in the last 20 tries at this way.
fn change(rule: Rule, slow: usize, tries: f64, right: f64) -> bool {
    match rule { Rule::Never => false, Rule::Timer(t) => tries >= t, Rule::After(t) => tries >= t && right < 0.15, Rule::TimesUsual(x) => tries >= x * SILENT[slow] && right < 0.15 }
}

struct Skill { slow: usize, silent: [Option<f64>; 3], done: [f64; 3], way: usize, tries: f64, best: f64, here: VecDeque<bool>, all: VecDeque<bool> }
impl Skill {
    fn new(slow: usize, rng: &mut StdRng) -> Self {
        let silent = loop {
            let w: [Option<f64>; 3] = std::array::from_fn(|_| { let (works, x) = (rng.gen_bool(0.5), rng.gen_range(0.7..1.3)); works.then_some(x * SILENT[slow]) });
            if w.iter().any(|x| x.is_some()) { break w; }
        };
        Skill { slow, silent, done: [0.0; 3], way: 0, tries: 0.0, best: 0.0, here: VecDeque::new(), all: VecDeque::new() }
    }
    fn level(&self) -> f64 { self.silent[self.way].map_or(0.0, |q| ((self.done[self.way] - q) / CLIMB[self.slow]).clamp(0.0, 1.0)) }
    /// One try. Returns true if the way changed afterwards.
    fn practise(&mut self, rule: Rule, kept: f64, rng: &mut StdRng) -> bool {
        let right = rng.gen::<f64>() < if self.best >= 1.0 { 1.0 } else { self.level() };
        self.done[self.way] += 1.0;
        self.tries += 1.0;
        self.best = self.best.max(self.level());
        self.here.push_back(right); if self.here.len() > 20 { self.here.pop_front(); }
        self.all.push_back(!right); if self.all.len() > 100 { self.all.pop_front(); }
        let go = self.best < 1.0 && change(rule, self.slow, self.tries, share(&self.here, 0, self.here.len()));
        if go { self.done[self.way] *= kept; self.way = (self.way + 1) % 3; self.tries = 0.0; self.here.clear(); }
        go
    }
}

/// Every MARK steps: average skill at quick and slow skills, and changes of way so far.
fn run(rule: Rule, kept: f64, seed: u64) -> Vec<[f64; 3]> {
    let mut world = StdRng::seed_from_u64(seed); // the same world for every child
    let mut rng = StdRng::seed_from_u64(seed ^ 0x5eed);
    let mut kinds: Vec<usize> = (0..16).map(|i| i / 8).collect();
    kinds.shuffle(&mut world);
    let mut skills: Vec<Skill> = kinds.iter().map(|k| Skill::new(*k, &mut world)).collect();
    let (mut better, mut surprise) = ([0f64; 16], [1f64; 16]);
    let mut felt: VecDeque<f64> = VecDeque::new();
    let (mut s, mut heat, mut spell, mut changes) = (N / 2 * N + N / 2, 2.0f64, 0usize, 0f64);
    let mut out = vec![];
    for step in 0..STEPS {
        if spell > 0 { spell -= 1; if spell == 0 { felt.clear(); } }
        else if step >= WARMUP && felt.len() == 100 && felt.iter().sum::<f64>() < 5.0 { spell = 50; }
        let b = if step < WARMUP { rng.gen_range(0..4) } else {
            let want: [f64; 4] = std::array::from_fn(|b| { let t = tile(press(s, b)); (if spell > 0 { surprise[t] } else { better[t] }) / heat });
            let mx = want.iter().cloned().fold(f64::MIN, f64::max);
            let e = want.map(|x| (x - mx).exp());
            let mut r = rng.gen::<f64>() * e.iter().sum::<f64>();
            let mut pick = 3;
            for (i, x) in e.iter().enumerate() { if r < *x { pick = i; break; } r -= x; }
            pick
        };
        let t = tile(s);
        if skills[t].practise(rule, kept, &mut rng) { changes += 1.0; }
        let (q, n) = (&skills[t].all, skills[t].all.len());
        better[t] = if n < 20 { 0.0 } else { (share(q, 0, n / 2) - share(q, n / 2, n)).max(0.0) };
        surprise[t] = share(q, n.saturating_sub(20), n);
        if spell == 0 { felt.push_back(better[t]); if felt.len() > 100 { felt.pop_front(); } }
        if step >= WARMUP { heat = (heat * 0.995).max(0.01); }
        s = press(s, b);
        if (step + 1) % MARK == 0 {
            let mut o = [0.0, 0.0, changes];
            for k in &skills { o[k.slow] += k.best / 8.0; }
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
    if std::env::args().nth(2).is_some() { return after(worlds); }
    let all = [("alone, never changes", Rule::Never), ("alone, tries another way", Rule::After(20.0)), ("with her", Rule::TimesUsual(1.5)),
        ("impatient parent", Rule::TimesUsual(0.5)), ("waits too long", Rule::TimesUsual(5.0)), ("timer", Rule::Timer(100.0)), ("same patience for everything", Rule::After(130.0))];
    let at = |step: usize| step / MARK - 1;
    let mean = |x: &[f64; 3]| 50.0 * (x[0] + x[1]);
    println!("| Child | Average skill at 8,000 % | Quick | Slow | At 20,000 % | Steps to 50% skill (never counts as 20,000) | Never reached 50% | Changes of way by 8,000 |\n|---|---|---|---|---|---|---|---|");
    let runs: Vec<Vec<Vec<[f64; 3]>>> = std::thread::scope(|sc| {
        let h: Vec<_> = all.iter().map(|(_, r)| sc.spawn(move || (0..worlds).map(|i| run(*r, 0.5, 100_000 + i)).collect())).collect();
        h.into_iter().map(|x| x.join().unwrap()).collect()
    });
    let pick = |i: usize, f: &dyn Fn(&Vec<[f64; 3]>) -> f64| -> Vec<f64> { runs[i].iter().map(f).collect() };
    let half = |r: &Vec<[f64; 3]>| r.iter().position(|x| mean(x) >= 50.0).map_or(STEPS, |i| (i + 1) * MARK) as f64;
    for (i, (name, _)) in all.iter().enumerate() {
        let show = |f: &dyn Fn(&Vec<[f64; 3]>) -> f64, d: usize| { let (m, e) = stat(&pick(i, f)); format!("{m:.d$} ±{e:.d$}") };
        let never = pick(i, &|r| if mean(&r[at(STEPS)]) < 50.0 { 100.0 } else { 0.0 });
        println!("| {name} | {} | {} | {} | {} | {} | {:.1}% | {:.0} |", show(&|r| mean(&r[at(MAIN)]), 1), show(&|r| 100.0 * r[at(MAIN)][0], 1), show(&|r| 100.0 * r[at(MAIN)][1], 1),
            show(&|r| mean(&r[at(STEPS)]), 1), show(&half, 0), stat(&never).0, stat(&pick(i, &|r| r[at(MAIN)][2])).0);
    }
    let diff = |a: usize, b: usize, f: &dyn Fn(&Vec<[f64; 3]>) -> f64| { let (m, e) = stat(&pick(a, f).iter().zip(pick(b, f)).map(|(x, y)| x - y).collect::<Vec<_>>()); format!("{m:+.1} ±{e:.1}") };
    println!("\nPaired differences\n");
    println!("- B1, steps to 50%, waits too long minus with her: {}", diff(4, 2, &half));
    println!("- B2, skill at 20,000, waits too long minus impatient: {}", diff(4, 3, &|r| mean(&r[at(STEPS)])));
    println!("- B3, skill at 20,000, waits too long minus with her: {}", diff(4, 2, &|r| mean(&r[at(STEPS)])));
    for i in [0, 1, 3, 4, 5, 6] { println!("- C1/C2, skill at 8,000, with her minus {}: {}", all[i].0, diff(2, i, &|r| mean(&r[at(MAIN)]))); }
    println!("- C3, slow skills at 8,000, tries another way minus never changes: {}", diff(1, 0, &|r| 100.0 * r[at(MAIN)][1]));
    println!("\nAverage skill over time, %\n\n| Step | Never | Another way | With her | Impatient | Too long | Timer | Same patience |\n|---|---|---|---|---|---|---|---|");
    for step in [500, 1000, 2000, 3000, 4000, 6000, 8000, 10000, 12000, 16000, 20000] {
        let c: Vec<String> = (0..7).map(|i| format!("{:.1}", stat(&pick(i, &|r| mean(&r[at(step)]))).0)).collect();
        println!("| {step} | {} |", c.join(" | "));
    }
}

/// Written after the main results. How much depends on the patience chosen, and on losing practice?
fn after(worlds: u64) {
    let mut rules: Vec<(String, Rule)> = [0.5, 0.8, 1.0, 1.25, 1.5, 2.0, 3.0, 5.0].iter().map(|x| (format!("{x} times the usual"), Rule::TimesUsual(*x))).collect();
    for t in [60.0, 130.0, 225.0, 400.0] { rules.push((format!("{t} tries for everything"), Rule::After(t))); }
    for kept in [1.0, 0.5, 0.0] {
        println!("\n### Practice kept when leaving a way: {:.0}%\n\n| Changes way after no sign for | Average skill at 8,000 % | At 20,000 % | Steps to 50% | Steps to 90% |\n|---|---|---|---|---|", 100.0 * kept);
        let rows: Vec<String> = std::thread::scope(|sc| {
            let h: Vec<_> = rules.iter().map(|(name, r)| sc.spawn(move || {
                let v: Vec<_> = (0..worlds).map(|i| run(*r, kept, 105_000 + i)).collect();
                let mean = |x: &[f64; 3]| 50.0 * (x[0] + x[1]);
                let skill = |step: usize| { let (m, e) = stat(&v.iter().map(|r| mean(&r[step / MARK - 1])).collect::<Vec<_>>()); format!("{m:.1} ±{e:.1}") };
                let reach = |goal: f64| {
                    let mut t: Vec<usize> = v.iter().map(|r| r.iter().position(|x| mean(x) >= goal).map_or(usize::MAX, |i| (i + 1) * MARK)).collect();
                    t.sort();
                    if t[t.len() / 2] == usize::MAX { "not by 20,000".to_string() } else { t[t.len() / 2].to_string() }
                };
                format!("| {name} | {} | {} | {} | {} |", skill(MAIN), skill(STEPS), reach(50.0), reach(90.0))
            })).collect();
            h.into_iter().map(|x| x.join().unwrap()).collect()
        });
        println!("{}", rows.join("\n"));
    }
    println!("\nSteps are the median world.");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_rule_changes_when_it_should() {
        assert!(!change(Rule::Never, 1, 9999.0, 0.0));
        assert!(!change(Rule::TimesUsual(1.5), 1, 224.0, 0.0) && change(Rule::TimesUsual(1.5), 1, 225.0, 0.0) && change(Rule::TimesUsual(1.5), 0, 30.0, 0.0));
        assert!(!change(Rule::TimesUsual(1.5), 1, 500.0, 0.5) && change(Rule::Timer(100.0), 1, 100.0, 0.9));
    }
    #[test]
    fn a_working_way_is_silent_then_mastered_and_a_dead_one_never_is() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut k = Skill::new(1, &mut rng);
        k.silent = [Some(150.0), None, None];
        for _ in 0..150 { k.practise(Rule::Never, 0.5, &mut rng); }
        assert_eq!(k.best, 0.0);
        for _ in 0..150 { k.practise(Rule::Never, 0.5, &mut rng); }
        assert_eq!(k.best, 1.0);
        let mut k = Skill::new(1, &mut rng);
        k.silent = [None, Some(150.0), None];
        for _ in 0..2000 { k.practise(Rule::Never, 0.5, &mut rng); }
        assert_eq!(k.best, 0.0);
    }
}
