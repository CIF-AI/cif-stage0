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

// The same learner with room to grow: buttons 4 to 7 jump two squares. See examples/progress.rs.
export class Grower {
  constructor(seeks, seed, size = 8) {
    Object.assign(this, { seeks, size, random: rng(seed), buttons: 4, steps: 0, heat: 2, known: 0, fresh: 0 });
    this.square = (size / 2) * size + size / 2;
    this.seen = new Set(); this.tries = new Float64Array(size * size * 8);
    this.news = Array.from({ length: 8 }, () => []);
  }
  choose() {
    const n = this.buttons;
    if (this.steps < 100) return Math.floor(this.random() * n);
    const want = Array.from({ length: n }, (_, b) => {
      const q = this.news[b];
      return (this.seeks === 'familiar' ? Math.log(this.tries[this.square * 8 + b] + 1) : q.length < 20 ? 0 : Math.max(0, q.reduce((t, x, i) => t + (i < 10 ? +x : -x), 0) / 10)) / this.heat;
    });
    const top = Math.max(...want), e = want.map((w) => Math.exp(w - top));
    let r = this.random() * e.reduce((x, y) => x + y, 0);
    for (let b = 0; b < n; b++) { if (r < e[b]) return b; r -= e[b]; }
    return n - 1;
  }
  step() {
    const b = this.choose(), k = this.square * 8 + b, learned = !this.seen.has(k);
    if (learned) { this.seen.add(k); this.known++; }
    if (b > 3) this.fresh++;
    this.tries[k]++; this.news[b].push(learned); if (this.news[b].length > 20) this.news[b].shift();
    if (this.steps >= 100) this.heat = Math.max(.01, this.heat * .995);
    this.square = move(this.size, this.square, b % 4); if (b > 3) this.square = move(this.size, this.square, b % 4);
    this.steps++;
  }
}

// One quarter of the board shows static that can't be learned. See examples/noise.rs.
export const isStatic = (s) => s >> 3 < 4 && s % 8 < 4;
export class Wanderer {
  constructor(seeks, seed) {
    Object.assign(this, { seeks, random: rng(seed), square: 36, steps: 0, heat: 2, known: 0, inside: 0 });
    this.tries = new Float64Array(256); this.memory = new Int32Array(256).fill(-1); this.surprised = new Uint8Array(256).fill(1);
    this.recent = [[], [], [], []];
  }
  quarter(s) { return (s >> 5) * 2 + (s % 8 >> 2); }
  interest(s, b) {
    const k = s * 4 + b;
    if (this.seeks === 'new') return -Math.log(this.tries[k] + 1);
    if (this.seeks === 'surprise') return this.surprised[k];
    if (this.seeks !== 'progress') return 0;
    const q = this.recent[this.quarter(s)];
    if (q.length < 20) return 0;
    return Math.max(0, q.reduce((t, x, i) => t + (i < 10 ? x : -x), 0) / 10);
  }
  choose() {
    if (this.steps < 100 || this.seeks === 'random') return Math.floor(this.random() * 4);
    const s = this.square, want = [0, 1, 2, 3].map((b) => {
      const to = move(8, s, b);
      const ahead = this.tries[s * 4 + b] ? Math.max(...[0, 1, 2, 3].map((x) => this.interest(to, x))) : this.seeks === 'surprise' ? 1 : 0;
      return (this.interest(s, b) + ahead) / this.heat;
    });
    const top = Math.max(...want), e = want.map((w) => Math.exp(w - top));
    let r = this.random() * e.reduce((x, y) => x + y, 0);
    for (let b = 0; b < 4; b++) { if (r < e[b]) return b; r -= e[b]; }
    return 3;
  }
  step() {
    const s = this.square, b = this.choose(), k = s * 4 + b, noisy = isStatic(s);
    const shown = noisy ? Math.floor(this.random() * 1000) : k, surprise = this.memory[k] !== shown ? 1 : 0;
    this.memory[k] = shown; this.surprised[k] = surprise; this.tries[k]++;
    if (noisy) this.inside++; else this.known += surprise;
    const q = this.recent[this.quarter(s)]; q.push(surprise); if (q.length > 20) q.shift();
    if (this.steps >= 100) this.heat = Math.max(.01, this.heat * .995);
    this.square = move(8, s, b); this.steps++;
  }
}

// Skills that take practice, one per 2x2 tile, and a dot that can change its mindset. See examples/practice.rs.
// Kinds: 0 easy, 1 steady, 2 slow start, 3 impossible.
export const tileOf = (s) => (s >> 4) * 4 + (s % 8 >> 1);
export const skillAt = (kind, t) => [Math.min(1, t / 5), Math.min(1, t / 400), Math.min(1, Math.max(0, (t - 200) / 200)), 0][kind];
export class Practiser {
  constructor(seeks, seed, kinds) {
    Object.assign(this, { seeks, random: rng(seed), kinds, square: 36, steps: 0, heat: 2, spell: 0, felt: [], sum: 0 });
    this.tries = new Array(16).fill(0); this.wrong = this.tries.map(() => []); this.better = new Array(16).fill(0); this.surprise = new Array(16).fill(1);
  }
  skill(t) { return skillAt(this.kinds[t], this.tries[t]); }
  mean(kind) {
    const on = [...this.kinds.keys()].filter((t) => (kind === undefined ? this.kinds[t] < 3 : this.kinds[t] === kind));
    return on.reduce((x, t) => x + this.skill(t), 0) / on.length;
  }
  step() {
    let now = this.seeks;
    if (now === 'mindset') {
      if (this.spell) { if (!--this.spell) { this.felt = []; this.sum = 0; } } else if (this.felt.length === 100 && this.sum / 100 < .05) this.spell = 50;
      now = this.spell ? 'surprise' : 'better';
    }
    const s = this.square;
    let b = 3;
    if (this.steps < 100) b = Math.floor(this.random() * 4);
    else {
      const want = [0, 1, 2, 3].map((x) => { const t = tileOf(move(8, s, x)); return (now === 'least' ? -Math.log(this.tries[t] + 1) : this[now][t]) / this.heat; });
      const top = Math.max(...want), e = want.map((w) => Math.exp(w - top));
      let r = this.random() * e.reduce((x, y) => x + y, 0);
      for (let i = 0; i < 4; i++) { if (r < e[i]) { b = i; break; } r -= e[i]; }
    }
    const t = tileOf(s), q = this.wrong[t], share = (a) => a.reduce((x, y) => x + y, 0) / a.length;
    q.push(this.random() >= this.skill(t) ? 1 : 0); if (q.length > 100) q.shift();
    this.tries[t]++;
    const h = q.length >> 1;
    this.better[t] = q.length < 20 ? 0 : Math.max(0, share(q.slice(0, h)) - share(q.slice(h)));
    this.surprise[t] = share(q.slice(-20));
    if (!this.spell) { this.felt.push(this.better[t]); this.sum += this.better[t]; if (this.felt.length > 100) this.sum -= this.felt.shift(); }
    if (this.steps >= 100) this.heat = Math.max(.01, this.heat * .995);
    this.square = move(8, s, b); this.steps++;
  }
}

// Each skill has three ways in, and a parent who decides when to try another. See examples/another_way.rs.
// Skills: { slow, ways: [tries before it shows, or 0 if it never works] }
const SILENT = [20, 150], CLIMB = [40, 150];
export function waysWorld(random) {
  const slow = Array.from({ length: 16 }, (_, i) => i >> 3);
  for (let i = 15; i; i--) { const j = Math.floor(random() * (i + 1)); [slow[i], slow[j]] = [slow[j], slow[i]]; }
  return slow.map((k) => {
    let ways;
    do ways = [0, 1, 2].map(() => (random() < .5 ? (.7 + .6 * random()) * SILENT[k] : 0)); while (!ways.some(Boolean));
    return { slow: k, ways };
  });
}
export class Raised {
  constructor(patience, kept, world, seed, { cost = 0, winsUnder = 0 } = {}) { // see examples/giving_up.rs
    Object.assign(this, { cost, winsUnder, wins: 0, patience, kept, random: rng(seed), square: 36, steps: 0, heat: 2, spell: 0, felt: [], sum: 0, reached: 0 });
    this.skills = world.map((w) => ({ ...w, done: [0, 0, 0], way: 0, tries: 0, best: 0, here: [], wrong: [], better: 0, surprise: 1, sure: 1, helping: false }));
  }
  mean() { return this.skills.reduce((x, k) => x + k.best, 0) / 16; }
  level(k) { return k.ways[k.way] ? Math.min(1, Math.max(0, (k.done[k.way] - k.ways[k.way]) / CLIMB[k.slow])) : 0; }
  step() {
    if (this.spell) { if (!--this.spell) { this.felt = []; this.sum = 0; } } else if (this.felt.length === 100 && this.sum < 5) this.spell = 50;
    const s = this.square, share = (a) => a.reduce((x, y) => x + y, 0) / (a.length || 1);
    let b = 3;
    if (this.steps < 100) b = Math.floor(this.random() * 4);
    else {
      const want = [0, 1, 2, 3].map((x) => { const k = this.skills[tileOf(move(8, s, x))]; return k.sure * k[this.spell ? 'surprise' : 'better'] / this.heat; });
      const top = Math.max(...want), e = want.map((w) => Math.exp(w - top));
      let r = this.random() * e.reduce((x, y) => x + y, 0);
      for (let i = 0; i < 4; i++) { if (r < e[i]) { b = i; break; } r -= e[i]; }
    }
    const k = this.skills[tileOf(s)];
    if (k.sure < this.winsUnder) k.helping = true;
    if (k.sure >= .5) k.helping = false;
    if (k.helping && k.best < 1) { k.sure += .2 * (1 - k.sure); this.wins++; } else if (this.random() < k.sure) this.practise(k, share);
    if (!this.spell) { this.felt.push(k.better); this.sum += k.better; if (this.felt.length > 100) this.sum -= this.felt.shift(); }
    if (this.steps >= 100) this.heat = Math.max(.01, this.heat * .995);
    this.square = move(8, s, b); this.steps++;
    if (!this.reached && this.mean() >= .9) this.reached = this.steps;
  }
  practise(k, share) {
    const right = this.random() < (k.best >= 1 ? 1 : this.level(k)) ? 1 : 0;
    k.done[k.way]++; k.tries++; k.best = Math.max(k.best, this.level(k));
    k.sure = right ? k.sure + .2 * (1 - k.sure) : k.sure * (1 - this.cost);
    k.here.push(right); if (k.here.length > 20) k.here.shift();
    k.wrong.push(1 - right); if (k.wrong.length > 100) k.wrong.shift();
    if (k.best < 1 && k.tries >= this.patience * SILENT[k.slow] && share(k.here) < .15) { k.done[k.way] *= this.kept; k.way = (k.way + 1) % 3; k.tries = 0; k.here = []; }
    const q = k.wrong, h = q.length >> 1;
    k.better = q.length < 20 ? 0 : Math.max(0, share(q.slice(0, h)) - share(q.slice(h)));
    k.surprise = share(q.slice(-20));
  }
}

export function average(options, worlds = 20, steps = 5000, seed = 1) {
  let exam = 0, recent = 0;
  for (let i = 0; i < worlds; i++) {
    const l = new Learner({ ...options, seed: seed + i * 7919 }).run(steps);
    exam += l.exam(); recent += l.recentScore();
  }
  return { exam: exam / worlds, recent: recent / worlds };
}
