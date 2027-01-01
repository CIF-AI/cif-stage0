// Small live versions of the models and mechanisms in the papers. No drawing in here.
import { rng } from './sim.js';
export { rng };

// March 1991: 50 people and one official view of 30 facts about the world.
export class March {
  constructor({ copy = .5, listen = .5, people = 50, facts = 30, seed = 1 } = {}) {
    Object.assign(this, { copy, listen, people, facts, random: rng(seed), period: 0 });
    this.truth = Array.from({ length: facts }, () => (this.random() < .5 ? 1 : -1));
    this.code = Array(facts).fill(0);
    this.minds = Array.from({ length: people }, () => Array.from({ length: facts }, () => Math.floor(this.random() * 3) - 1));
  }
  score(view) { return view.reduce((n, v, i) => n + (v === this.truth[i]), 0) / this.facts; }
  // March scores a view by right minus wrong when deciding who knows more than the code.
  rank(view) { return view.reduce((n, v, i) => n + v * this.truth[i], 0); }
  step() {
    const old = this.code.slice(), bar = this.rank(old);
    const better = this.minds.filter((m) => this.rank(m) > bar).map((m) => m.slice());
    for (const m of this.minds) for (let i = 0; i < this.facts; i++) if (old[i] !== 0 && m[i] !== old[i] && this.random() < this.copy) m[i] = old[i];
    for (let i = 0; i < this.facts; i++) {
      let yes = 0, no = 0;
      for (const m of better) { if (m[i] > 0) yes++; else if (m[i] < 0) no++; }
      const k = Math.abs(yes - no), want = Math.sign(yes - no);
      if (k && want !== old[i] && this.random() < 1 - (1 - this.listen) ** k) this.code[i] = want;
    }
    this.period++;
  }
  people_() { return this.minds.reduce((n, m) => n + this.score(m), 0) / this.people; }
}

// The hot stove effect: everyone judges the same average cafe. True quality is 0.
export class Stove {
  constructor({ people = 100, seed = 1 } = {}) {
    this.random = rng(seed); this.round = 0;
    this.all = Array.from({ length: people }, () => { const x = this.visit(); return { view: x, n: 1, back: true }; });
  }
  visit() { let u = 0; while (!u) u = this.random(); return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * this.random()); }
  step(free) {
    for (const p of this.all) { p.back = !free || p.view > 0; if (p.back) { p.view += (this.visit() - p.view) / (p.n + 1); p.n++; } }
    this.round++;
  }
  sour() { return this.all.filter((p) => p.view < -.25).length; }
  mean() { return this.all.reduce((s, p) => s + p.view, 0) / this.all.length; }
}

// Learning progress: an easy thing, a hard thing and pure noise. Error is measured, not given.
export const ACTIVITIES = ['easy', 'hard', 'noise'];
export function wander(seek, steps = 1500, seed = 1) {
  const random = rng(seed), tries = [0, 0, 0], errors = [[], [], []], log = [];
  const avg = (a) => a.reduce((x, y) => x + y, 0) / a.length;
  for (let t = 0; t < steps; t++) {
    let pick = Math.floor(random() * 3);
    if (Math.min(...errors.map((e) => e.length)) >= 40 && random() > .15) {
      const s = errors.map((e) => {
        const now = avg(e.slice(-20)), then = avg(e.slice(-40, -20));
        return seek === 'certain' ? -now : seek === 'surprise' ? now : then - now;
      });
      pick = s.indexOf(Math.max(...s));
    }
    const k = tries[pick]++;
    const e = pick === 0 ? Math.exp(-k / 25) : pick === 1 ? Math.exp(-k / 400) : 1;
    // Noise looks like a fresh random miss each time. The others shrink as they are learned.
    errors[pick].push(pick === 2 ? .5 + random() : e * (.9 + .2 * random()));
    log.push(pick);
  }
  return { log, left: [Math.exp(-tries[0] / 25), Math.exp(-tries[1] / 400)] };
}

// The noisy TV: a curious walker in a 9 by 9 room heads for whatever surprises it most.
export class Room {
  constructor({ tv = false, size = 9, seed = 1 } = {}) {
    Object.assign(this, { size, tv: tv ? 3 * size + 4 : -1, random: rng(seed), steps: 0 });
    this.at = Math.floor(size * size / 2); this.visits = Array(size * size).fill(0); this.visits[this.at] = 1; this.watched = 0;
  }
  near(s) { const n = this.size, r = Math.floor(s / n), c = s % n; return [r > 0 && s - n, r < n - 1 && s + n, c > 0 && s - 1, c < n - 1 && s + 1, s].filter((x) => x !== false); }
  surprise(s) { return s === this.tv ? 1 : 1 / (1 + this.visits[s]) ** 2; }
  step() {
    let v = this.visits.map(() => 0);
    for (let k = 0; k < 24; k++) v = v.map((_, s) => Math.max(...this.near(s).map((t) => this.surprise(t) + .9 * v[t])));
    const go = this.near(this.at), worth = go.map((t) => this.surprise(t) + .9 * v[t] + this.random() * 1e-3);
    this.at = this.random() < .1 ? go[Math.floor(this.random() * go.length)] : go[worth.indexOf(Math.max(...worth))];
    this.visits[this.at]++; this.steps++; if (this.at === this.tv) this.watched++;
  }
  seen() { return this.visits.filter(Boolean).length; }
}

// Catastrophic forgetting: a real small network learns the ones sums, then the twos.
export const ONES = [], TWOS = [];
for (let i = 1; i <= 9; i++) { ONES.push([i, 1]); if (i > 1) ONES.push([1, i]); TWOS.push([i, 2]); if (i !== 2) TWOS.push([2, i]); }
export class Sums {
  constructor({ hidden = 24, rate = .15, seed = 1 } = {}) {
    Object.assign(this, { h: hidden, rate, random: rng(seed) });
    const make = (a, b) => Array.from({ length: a }, () => Array.from({ length: b }, () => this.random() * .6 - .3));
    this.w = make(19, hidden); this.o = make(10, hidden + 1);
  }
  run([a, b]) {
    const on = [a - 1, 9 + b - 1, 18];
    const h = Array.from({ length: this.h }, (_, j) => Math.tanh(on.reduce((s, i) => s + this.w[i][j], 0)));
    const z = this.o.map((r) => r[this.h] + h.reduce((s, x, j) => s + x * r[j], 0)), m = Math.max(...z);
    const e = z.map((x) => Math.exp(x - m)), t = e.reduce((x, y) => x + y, 0);
    return { on, h, p: e.map((x) => x / t) };
  }
  answer(f) { const { p } = this.run(f); return p.indexOf(Math.max(...p)) + 2; }
  learn(f) {
    const { on, h, p } = this.run(f); p[f[0] + f[1] - 2] -= 1;
    const back = h.map((x, j) => (1 - x * x) * p.reduce((s, e, k) => s + e * this.o[k][j], 0));
    p.forEach((e, k) => { h.forEach((x, j) => { this.o[k][j] -= this.rate * e * x; }); this.o[k][this.h] -= this.rate * e; });
    for (const i of on) back.forEach((g, j) => { this.w[i][j] -= this.rate * g; });
  }
  pass(facts) { const a = facts.map((f) => [this.random(), f]).sort((x, y) => x[0] - y[0]); for (const [, f] of a) this.learn(f); }
  right(facts) { return facts.filter((f) => this.answer(f) === f[0] + f[1]).length; }
}

// Passive learning: two learners get the same lessons, but only one chooses them.
export class Tandem {
  constructor({ doors = 8, own = 0, seed = 1 } = {}) {
    this.random = rng(seed); this.own = own; this.steps = 0;
    this.truth = Array.from({ length: doors }, () => this.random());
    const hunch = () => Array.from({ length: doors }, () => this.random() * 1.2);
    this.driver = hunch(); this.rider = hunch(); this.last = -1;
  }
  best(v) { return v.indexOf(Math.max(...v)); }
  step() {
    const mine = this.random() < this.own, d = this.best(mine ? this.rider : this.driver);
    const got = this.truth[d] + (this.random() - .5) * .1;
    for (const v of [this.driver, this.rider]) v[d] += .3 * (got - v[d]);
    this.last = d; this.steps++;
  }
  // How good is the door each would choose alone, compared with the best door?
  result(v) { return this.truth[this.best(v)] / Math.max(...this.truth); }
}

// The dark room: surprise depends on what you expect. Expectation runs 0 (stillness) to 1 (life).
export const surprise = (expects, room) => -Math.log2(Math.max(.02, room === 'dark' ? 1 - expects : expects));
