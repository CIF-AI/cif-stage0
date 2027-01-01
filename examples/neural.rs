//! Harder test: does the discovery survive in a different kind of learner?
//! A one-hidden-layer neural network replaces the memory table, and its own
//! certainty (low entropy) replaces "how often have I seen this?".
//! Usage: cargo run --release --example neural -- tune|main
use cif_stage0::exam::true_move;
use rand::{rngs::StdRng, Rng, SeedableRng};

const N: usize = 5;
const H: usize = 32;
const STEPS: usize = 5000;
const WARMUP: usize = 100;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// One input per square, one output per square: nothing tells it that squares are alike.
    Squares,
    /// Separate row and column inputs and outputs: it can carry a lesson to new squares.
    RowCol,
}

struct Net { shape: Shape, ni: usize, no: usize, w: Vec<f64>, m: Vec<f64>, v: Vec<f64>, t: i32, lr: f64 }

impl Net {
    fn new(shape: Shape, lr: f64, rng: &mut StdRng) -> Self {
        let (ni, no) = match shape { Shape::Squares => (N * N + 4, N * N), Shape::RowCol => (2 * N + 4, 2 * N) };
        let k = (ni + 1) * H + (H + 1) * no;
        let w = (0..k).map(|_| rng.gen_range(-0.3..0.3)).collect();
        Net { shape, ni, no, w, m: vec![0.0; k], v: vec![0.0; k], t: 0, lr }
    }
    /// Inputs that are switched on (all others are zero).
    fn on(&self, p: (usize, usize), a: usize) -> Vec<usize> {
        match self.shape {
            Shape::Squares => vec![p.0 * N + p.1, N * N + a, self.ni],
            Shape::RowCol => vec![p.0, N + p.1, 2 * N + a, self.ni],
        }
    }
    fn heads(&self) -> Vec<(usize, usize)> {
        match self.shape { Shape::Squares => vec![(0, N * N)], Shape::RowCol => vec![(0, N), (N, 2 * N)] }
    }
    fn forward(&self, on: &[usize]) -> (Vec<f64>, Vec<f64>) {
        let h: Vec<f64> = (0..H).map(|j| on.iter().map(|&i| self.w[i * H + j]).sum::<f64>().tanh()).collect();
        let base = (self.ni + 1) * H;
        let mut o: Vec<f64> = (0..self.no).map(|k| {
            let row = &self.w[base + k * (H + 1)..base + (k + 1) * (H + 1)];
            row[H] + h.iter().zip(row).map(|(a, b)| a * b).sum::<f64>()
        }).collect();
        for (s, e) in self.heads() {
            let mx = o[s..e].iter().cloned().fold(f64::MIN, f64::max);
            let z: f64 = o[s..e].iter().map(|x| (x - mx).exp()).sum();
            for x in &mut o[s..e] { *x = (*x - mx).exp() / z; }
        }
        (h, o)
    }
    fn guess(&self, p: (usize, usize), a: usize) -> (usize, usize) {
        let (_, o) = self.forward(&self.on(p, a));
        let best = |s: usize, e: usize| (s..e).max_by(|&i, &j| o[i].partial_cmp(&o[j]).unwrap()).unwrap() - s;
        match self.shape { Shape::Squares => { let b = best(0, N * N); (b / N, b % N) } Shape::RowCol => (best(0, N), best(N, 2 * N)) }
    }
    /// Entropy of its own prediction: 0 = completely certain.
    fn doubt(&self, p: (usize, usize), a: usize) -> f64 {
        self.forward(&self.on(p, a)).1.iter().map(|&x| if x > 1e-12 { -x * x.ln() } else { 0.0 }).sum()
    }
    /// One Adam step on a small batch.
    fn learn(&mut self, batch: &[((usize, usize), usize, (usize, usize))]) {
        let mut g = vec![0.0; self.w.len()];
        let base = (self.ni + 1) * H;
        for &(p, a, q) in batch {
            let on = self.on(p, a);
            let (h, mut o) = self.forward(&on);
            match self.shape { Shape::Squares => o[q.0 * N + q.1] -= 1.0, Shape::RowCol => { o[q.0] -= 1.0; o[N + q.1] -= 1.0 } }
            let mut dh = [0.0; H];
            for k in 0..self.no {
                for j in 0..H {
                    g[base + k * (H + 1) + j] += o[k] * h[j];
                    dh[j] += o[k] * self.w[base + k * (H + 1) + j];
                }
                g[base + k * (H + 1) + H] += o[k];
            }
            for &i in &on { for j in 0..H { g[i * H + j] += dh[j] * (1.0 - h[j] * h[j]); } }
        }
        self.t += 1;
        let (c1, c2) = (1.0 - 0.9f64.powi(self.t), 1.0 - 0.999f64.powi(self.t));
        for i in 0..g.len() {
            let x = g[i] / batch.len() as f64;
            self.m[i] = 0.9 * self.m[i] + 0.1 * x;
            self.v[i] = 0.999 * self.v[i] + 0.001 * x * x;
            self.w[i] -= self.lr * (self.m[i] / c1) / ((self.v[i] / c2).sqrt() + 1e-8);
        }
    }
}

#[derive(Clone, Copy)]
struct Setup { shape: Shape, lr: f64, /// +1 seeks what it is sure of, 0 random, -1 seeks what it is unsure of
    seek: f64, cools: bool, /// past experiences practised again each step
    replay: usize, /// bottom row moves the dot at random
    static_row: bool }

/// (final exam, best exam along the way, recent score over the last 100 steps, share of time in the random row)
fn run(c: Setup, seed: u64) -> [f64; 4] {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut net = Net::new(c.shape, c.lr, &mut rng);
    let mut past = Vec::with_capacity(STEPS);
    let (mut p, mut temp) = ((N / 2, N / 2), 2.0f64);
    let (mut best, mut last, mut recent, mut noisy) = (0.0f64, 0.0, 0.0, 0.0);
    for step in 0..STEPS {
        let a = if step < WARMUP || c.seek == 0.0 { rng.gen_range(0..4) } else {
            let s: Vec<f64> = (0..4).map(|a| -c.seek * net.doubt(p, a) / temp).collect();
            let mx = s.iter().cloned().fold(f64::MIN, f64::max);
            let e: Vec<f64> = s.iter().map(|x| (x - mx).exp()).collect();
            let mut r = rng.gen::<f64>() * e.iter().sum::<f64>();
            let mut pick = 3;
            for (i, x) in e.iter().enumerate() { if r < *x { pick = i; break; } r -= x; }
            pick
        };
        let random_here = c.static_row && p.0 == N - 1;
        let q = true_move(N, p.0, p.1, if random_here { rng.gen_range(0..4) } else { a } as u8);
        if step >= STEPS - 100 { recent += (net.guess(p, a) == q) as usize as f64 / 100.0; }
        if step >= STEPS - 1000 { noisy += random_here as usize as f64 / 1000.0; }
        past.push((p, a, q));
        let mut batch = vec![(p, a, q)];
        for _ in 0..c.replay { batch.push(past[rng.gen_range(0..past.len())]); }
        net.learn(&batch);
        p = q;
        if step >= WARMUP && c.cools { temp = (temp * 0.995).max(0.01); }
        if step % 100 == 99 {
            let rows = if c.static_row { N - 1 } else { N };
            let mut ok = 0;
            for r in 0..rows { for k in 0..N { for a in 0..4 { ok += (net.guess((r, k), a) == true_move(N, r, k, a as u8)) as usize; } } }
            last = ok as f64 / (rows * N * 4) as f64;
            best = best.max(last);
        }
    }
    [last, best, recent, noisy]
}

fn report(name: &str, c: Setup, first: u64, seeds: u64) {
    let hs: Vec<_> = (0..8u64).map(|t| std::thread::spawn(move ||
        (0..seeds).filter(|s| s % 8 == t).map(|s| run(c, first + s)).collect::<Vec<_>>())).collect();
    let v: Vec<[f64; 4]> = hs.into_iter().flat_map(|h| h.join().unwrap()).collect();
    let n = v.len() as f64;
    let m = |i: usize| 100.0 * v.iter().map(|x| x[i]).sum::<f64>() / n;
    let sd = (v.iter().map(|x| (100.0 * x[0] - m(0)).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    let lo = v.iter().map(|x| x[0]).fold(1.0, f64::min);
    let hi = v.iter().map(|x| x[0]).fold(0.0, f64::max);
    println!("| {name} | {:.1} | ±{:.1} | {:.0}-{:.0} | {:.1} | {:.1} | {:.0} |", m(0), 1.96 * sd / n.sqrt(), 100.0 * lo, 100.0 * hi, m(1), m(2), m(3));
}

/// Chosen by `tune`, which only ever looks at random presses.
const LR: f64 = 0.01;

fn main() {
    println!("| Run | Final exam % | 95% interval | Range | Best exam % | Recent score % | % time in random row |\n|---|---|---|---|---|---|---|");
    let mode = std::env::args().nth(1).unwrap_or_default();
    for (sn, shape) in [("squares", Shape::Squares), ("row+col", Shape::RowCol)] {
        let b = Setup { shape, lr: LR, seek: 0.0, cools: true, replay: 8, static_row: false };
        if mode == "tune" {
            for lr in [0.001, 0.003, 0.01, 0.03] { for replay in [0, 8] {
                report(&format!("{sn} random lr={lr} replay={replay}"), Setup { lr, replay, ..b }, 100, 16);
            }}
            continue;
        }
        for (wn, seek) in [("seeks sure", 1.0), ("random", 0.0), ("seeks unsure", -1.0)] {
            report(&format!("{sn}, {wn}"), Setup { seek, ..b }, 9000, 40);
            report(&format!("{sn}, {wn}, no practice of old memories"), Setup { seek, replay: 0, ..b }, 9000, 40);
            report(&format!("{sn}, {wn}, one row random"), Setup { seek, static_row: true, ..b }, 9000, 40);
        }
        report(&format!("{sn}, seeks sure, never cools"), Setup { seek: 1.0, cools: false, ..b }, 9000, 40);
    }
}
