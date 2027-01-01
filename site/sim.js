// The Stage 0 learner, in the browser. Same rules as src/agent.rs: it remembers what
// each button did on each square, and prefers buttons it has pressed often before.
export const UP = 0, DOWN = 1, LEFT = 2, RIGHT = 3;

export function rng(seed) {
  let t = seed >>> 0;
  return () => {
    t = (t + 0x6d2b79f5) >>> 0;
    let x = Math.imul(t ^ (t >>> 15), 1 | t);
    x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x;
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}

export function move(size, square, button) {
  const r = Math.floor(square / size), c = square % size;
  if (button === UP) return r > 0 ? square - size : square;
  if (button === DOWN) return r < size - 1 ? square + size : square;
  if (button === LEFT) return c > 0 ? square - 1 : square;
  return c < size - 1 ? square + 1 : square;
}

export class Learner {
  // pull: 1 loves the familiar, 0 has no preference, -1 loves the new.
  constructor({ size = 5, pull = 1, settles = true, misfire = 0, warmup = 100, seed = 1 } = {}) {
    Object.assign(this, { size, pull, settles, misfire, warmup, random: rng(seed) });
    this.square = Math.floor(size / 2) * size + Math.floor(size / 2);
    this.heat = 2;
    this.steps = 0;
    this.seen = Array.from({ length: size * size * 4 }, () => new Map());
    this.tries = new Float64Array(size * size * 4);
    this.recent = [];
  }
  guess(square, button) {
    let best = null, most = 0;
    for (const [to, n] of this.seen[square * 4 + button]) if (n >= most) { best = to; most = n; }
    return best;
  }
  knows(square, button) { return this.guess(square, button) === move(this.size, square, button); }
  choose() {
    if (this.steps < this.warmup) return Math.floor(this.random() * 4);
    const score = [0, 1, 2, 3].map((b) => this.pull * Math.log(this.tries[this.square * 4 + b] + 1));
    const top = Math.max(...score);
    const weight = score.map((s) => Math.exp((s - top) / this.heat));
    let r = this.random() * weight.reduce((a, b) => a + b, 0);
    for (let b = 0; b < 4; b++) { if (r < weight[b]) return b; r -= weight[b]; }
    return 3;
  }
  press(button) {
    const from = this.square, guess = this.guess(from, button);
    const done = this.random() < this.misfire ? Math.floor(this.random() * 4) : button;
    const to = move(this.size, from, done);
    const key = from * 4 + button;
    this.seen[key].set(to, (this.seen[key].get(to) || 0) + 1);
    this.tries[key]++;
    this.recent.push(guess === to);
    if (this.recent.length > 100) this.recent.shift();
    this.square = to;
    this.steps++;
    if (this.steps >= this.warmup && this.settles) this.heat = Math.max(0.01, this.heat * 0.995);
    return { from, to, guess };
  }
  step() { return this.press(this.choose()); }
  run(n) { for (let i = 0; i < n; i++) this.step(); return this; }
  known() {
    let n = 0;
    for (let s = 0; s < this.size * this.size; s++) for (let b = 0; b < 4; b++) n += this.knows(s, b);
    return n;
  }
  total() { return this.size * this.size * 4; }
  exam() { return this.known() / this.total(); }
  recentScore() { return this.recent.length ? this.recent.filter(Boolean).length / this.recent.length : 0; }
}

export function average(options, worlds = 20, steps = 5000, seed = 1) {
  let exam = 0, recent = 0;
  for (let i = 0; i < worlds; i++) {
    const l = new Learner({ ...options, seed: seed + i * 7919 }).run(steps);
    exam += l.exam(); recent += l.recentScore();
  }
  return { exam: exam / worlds, recent: recent / worlds };
}
