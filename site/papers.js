import { March, Stove, wander, Room, Sums, ONES, TWOS, Tandem, surprise } from './papers-sim.js';
const $ = (s, e = document) => e.querySelector(s);
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const pct = (x) => `${Math.round(x * 100)}%`;
const seed = () => crypto.getRandomValues(new Uint32Array(1))[0];
const ink = (n) => getComputedStyle(document.documentElement).getPropertyValue(`--${n}`).trim();
const repaint = []; // canvases need redrawing when the colours or the width change
for (const e of ['themechange', 'resize']) addEventListener(e, () => repaint.forEach((f) => f()));
// Drawings are laid out at the width they are shown, so labels stay readable on a phone.
const wide = (el) => Math.max(260, Math.min(760, $(el).clientWidth || 760));
const redraw = (f) => { repaint.push(f); f(); };
const say = (id, html) => { $(id).innerHTML = html; };

// Runs `tick` n times at a steady pace. Starting again on the same toy cancels the old run.
const running = {};
function play(name, n, ms, tick, draw, done) {
  const me = running[name] = {};
  if (calm) { for (let i = 0; i < n; i++) tick(i); draw(); done?.(); return; }
  let i = 0, t0 = performance.now();
  const frame = (now) => {
    if (running[name] !== me) return;
    const want = Math.min(n, Math.floor((now - t0) / ms) + 1);
    while (i < want) tick(i++);
    draw(); if (i < n) requestAnimationFrame(frame); else done?.();
  };
  requestAnimationFrame(frame);
}
function canvas(el, ratio, paint) {
  const draw = () => {
    const w = el.clientWidth, h = Math.round(w * ratio), d = devicePixelRatio || 1;
    el.width = w * d; el.height = h * d; el.style.height = `${h}px`;
    const c = el.getContext('2d'); c.scale(d, d); paint(c, w, h);
  };
  repaint.push(draw); draw(); return draw;
}
const bar = (name, v, label, kind = '') => `<div class="row"><div class="top"><span>${name}</span><b>${label}</b></div><div class="track"><div class="fill ${kind}" style="width:${v}%"></div></div></div>`;

// ---- March
{
  let m = new March({ seed: seed() }); const r = $('#march-r');
  const draw = canvas($('#march-c'), .5, (c, w, h) => {
    const col = { 1: ink('two'), '-1': ink('one'), 0: ink('dark') }, cw = w / m.facts, top = h * .09, rh = (h - top - 8) / m.people;
    const cell = (v, i) => col[v === 0 ? 0 : v === m.truth[i] ? 1 : -1];
    m.code.forEach((v, i) => { c.fillStyle = cell(v, i); c.fillRect(i * cw + .5, 0, cw - 1, top); });
    m.minds.forEach((p, k) => p.forEach((v, i) => { c.fillStyle = cell(v, i); c.fillRect(i * cw + .5, top + 8 + k * rh, cw - 1, Math.max(1, rh - .6)); }));
  });
  const label = () => { $('#march-o').textContent = `${pct(+r.value)} chance each round`; };
  r.oninput = label; label();
  const seen = {};
  $('#march-go').onclick = () => {
    const copy = +r.value; m = new March({ copy, seed: seed() });
    play('march', 80, 60, () => m.step(), draw, () => {
      let s = 0; for (let i = 0; i < 30; i++) { const x = new March({ copy, seed: seed() }); for (let k = 0; k < 80; k++) x.step(); s += x.score(x.code); }
      seen[copy] = s / 30;
      const all = Object.entries(seen).sort((a, b) => a[0] - b[0]).map(([k, v]) => `${pct(+k)}: ${pct(v)} right`).join(', ');
      say('#march-note', `This group’s official view is right about ${Math.round(m.score(m.code) * m.facts)} of 30 facts. Full red columns are mistakes everyone now shares. Average of 30 groups, by copying speed: <b>${all}</b>.`);
    });
  };
}

// ---- the hot stove
{
  let s = new Stove({ seed: seed() });
  const draw = () => {
    const W = wide('#stove-v'), H = W < 500 ? 210 : 250, x = (v) => W / 2 + Math.max(-2.6, Math.min(2.6, v)) * W * .178, g = W / 58;
    const tall = {}; for (const p of s.all) { const b = Math.round(x(p.view) / g); tall[b] = (tall[b] || 0) + 1; }
    const up = Math.min(g * .96, (H - 44) / Math.max(...Object.values(tall))), stack = {};
    const dots = s.all.map((p) => { const b = Math.round(x(p.view) / g); stack[b] = (stack[b] || 0) + 1; return `<circle cx="${b * g}" cy="${H - 34 - (stack[b] - .4) * up}" r="${g * .415}" fill="var(--${p.back ? 'two' : 'one'})"/>`; }).join('');
    say('#stove-v', `<svg viewBox="0 0 ${W} ${H + 10}" role="img" aria-label="Opinions after ${s.round + 1} rounds, average ${s.mean().toFixed(2)}"><line x1="${W / 2}" x2="${W / 2}" y1="0" y2="${H - 34}" stroke="var(--line-strong)" stroke-dasharray="4 4"/><line x1="20" x2="${W - 20}" y1="${H - 34}" y2="${H - 34}" stroke="var(--line-strong)"/>${dots}<text x="20" y="${H - 10}">Hate it</text><text x="${W / 2}" y="${H - 10}" text-anchor="middle">The truth: average</text><text x="${W - 20}" y="${H - 10}" text-anchor="end">Love it</text></svg>`);
  };
  redraw(draw);
  const go = (free) => { s = new Stove({ seed: seed() }); draw(); play('stove', 30, 110, () => s.step(free), draw, () => say('#stove-note', free
    ? `<b>${s.sour()} of 100</b> people still think it is clearly worse than it is. Red dots stopped going, so nothing will change their minds.`
    : `<b>${s.sour()} of 100</b> people still think it is clearly worse than it is. Going back fixed most bad luck.`)); };
  $('#stove-free').onclick = () => go(true); $('#stove-all').onclick = () => go(false);
}

// ---- the dark room
{
  const r = $('#dark-r');
  const draw = () => {
    const e = +r.value, d = surprise(e, 'dark'), l = surprise(e, 'lively'), even = Math.abs(d - l) < .05, inDark = d < l;
    const W = wide('#dark-v'), small = W < 500, R = W * .46, k = W / 760, T = small ? 96 : 170;
    const room = (x, name, fill, v, text) => `<rect x="${x}" y="0" width="${R}" height="${T}" rx="6" fill="${fill}"/><text class="strong" x="${x}" y="${T + 26}">${name}</text><text x="${small ? x : x + R}" y="${small ? T + 46 : T + 26}" ${small ? '' : 'text-anchor="end"'}>${text} surprise</text><rect x="${x}" y="${T + (small ? 58 : 38)}" width="${R}" height="12" fill="var(--track)"/><rect x="${x}" y="${T + (small ? 58 : 38)}" width="${Math.min(R, v / 4.4 * R)}" height="12" fill="var(--one)"/>`;
    const word = (v) => (v < .5 ? 'Little' : v < 1.5 ? 'Some' : 'A lot of');
    const lights = [[460, 40], [520, 95], [590, 35], [650, 110], [715, 55], [480, 135]].map(([a, b], i) => `<circle cx="${a * k}" cy="${b * T / 170}" r="${(8 + i % 3 * 5) * (small ? .55 : 1)}" fill="var(--${i % 2 ? 'two' : 'one'})"/>`).join('');
    say('#dark-v', `<svg viewBox="0 0 ${W} ${T + (small ? 72 : 54)}" role="img" aria-label="The creature is ${even ? 'between the rooms' : inDark ? 'in the dark room' : 'in the lively room'}">${room(0, 'Dark room', '#0d1310', d, word(d))}${room(W - R, 'Lively room', 'var(--dark)', l, word(l))}${lights}<circle r="${small ? 11 : 17}" fill="#f3eee3" stroke="#14201b" stroke-width="4" style="transition:transform .6s var(--ease);transform:translate(${even ? W / 2 : inDark ? R / 2 : W - R / 2}px,${T / 2}px)"/></svg>`);
    $('#dark-o').textContent = e < .35 ? 'Mostly stillness' : e > .65 ? 'Mostly life' : 'A bit of both';
    say('#dark-note', even ? 'Both rooms are equally surprising, so it can’t decide.' : inDark ? 'It stays in the dark. Nothing here surprises a creature that expects nothing.' : 'It leaves. For this creature, the dark room is the surprising place.');
  };
  r.oninput = draw; redraw(draw);
}

// ---- learning progress
{
  const names = ['Easy', 'Hard', 'Random'], col = ['var(--base)', 'var(--two)', 'var(--one)'];
  const why = {
    certain: 'It plays with the easy thing forever. Safe, and it stops learning.',
    surprise: 'It stares at the random thing, which never stops surprising it and never teaches it anything.',
    progress: 'Easy first, then hard, and very little time on the random thing. It made its own timetable.',
  };
  let paint = () => {}; repaint.push(() => paint());
  $('#prog-b').onclick = (e) => {
    const b = e.target.closest('button'); if (!b) return;
    document.querySelectorAll('#prog-b button').forEach((x) => x.setAttribute('aria-pressed', x === b));
    const { log, left } = wander(b.dataset.k, 1500, seed()), G = 30, size = log.length / G;
    const cols = Array.from({ length: G }, (_, g) => [0, 1, 2].map((k) => log.slice(g * size, (g + 1) * size).filter((v) => v === k).length / size));
    const draw = (n) => { const W = wide('#prog-v'), H = W < 500 ? 150 : 190; return say('#prog-v', `<div class="legend" style="margin:20px 0 14px">${names.map((x, k) => `<span><i class="key" style="background:${col[k]}"></i>${x}</span>`).join('')}</div><svg viewBox="0 0 ${W} ${H + 26}" role="img" aria-label="Share of time on each activity">${cols.slice(0, n).map((c, g) => { let y = H; return c.map((v, k) => { const h = v * H; y -= h; return `<rect x="${g * W / G + 1}" y="${y + 1}" width="${W / G - 2}" height="${Math.max(0, h - 2)}" fill="${col[k]}"/>`; }).join(''); }).join('')}<text x="0" y="${H + 22}">First turn</text><text x="${W}" y="${H + 22}" text-anchor="end">Turn 1,500</text></svg>`); };
    let n = 0; paint = () => draw(n); say('#prog-note', '');
    play('prog', G, 60, () => { n++; }, () => draw(n), () => say('#prog-note', `${why[b.dataset.k]} It has learned <b>${pct(1 - left[1])}</b> of the hard thing.`));
  };
}

// ---- the noisy TV
{
  let r = new Room({ seed: seed() });
  const draw = canvas($('#tv-c'), 1, (c, w) => {
    const u = w / r.size, top = 12;
    r.visits.forEach((v, s) => {
      const x = (s % r.size) * u, y = Math.floor(s / r.size) * u;
      c.globalAlpha = 1; c.fillStyle = ink('dark'); c.fillRect(x + 1, y + 1, u - 2, u - 2);
      if (v) { c.globalAlpha = .25 + .75 * Math.min(1, v / top); c.fillStyle = ink('two'); c.fillRect(x + 1, y + 1, u - 2, u - 2); }
      if (s === r.tv) { c.globalAlpha = 1; for (let i = 0; i < 36; i++) { c.fillStyle = Math.random() < .5 ? ink('text') : ink('surface'); c.fillRect(x + 3 + (i % 6) * (u - 6) / 6, y + 3 + Math.floor(i / 6) * (u - 6) / 6, (u - 6) / 6, (u - 6) / 6); } }
    });
    c.globalAlpha = 1; c.beginPath(); c.arc((r.at % r.size + .5) * u, (Math.floor(r.at / r.size) + .5) * u, u * .24, 0, 7); c.fillStyle = ink('one'); c.fill(); c.lineWidth = 3; c.strokeStyle = ink('surface'); c.stroke();
  });
  const go = (tv) => {
    r = new Room({ tv, seed: seed() }); let full = 0; say('#tv-note', '');
    play('tv', 200, 32, () => { r.step(); if (!full && r.seen() === 81) full = r.steps; }, () => { draw(); $('#tv-n').textContent = r.seen(); }, () => say('#tv-note', tv
      ? `After 200 steps it had spent <b>${pct(r.watched / r.steps)}</b> of its time on the TV. ${full ? 'It did see the whole room in the end.' : 'Part of the room is still unseen.'}`
      : `It saw the whole room in <b>${full || 'over 200'}</b> steps, because every new square was worth a look.`));
  };
  $('#tv-off').onclick = () => go(false); $('#tv-on').onclick = () => go(true);
}

// ---- catastrophic forgetting
{
  let net;
  const fresh = () => { do { net = new Sums({ seed: seed() }); for (let i = 0; i < 80; i++) net.pass(ONES); } while (net.right(ONES) < ONES.length); };
  const tiles = (f) => f.map(([a, b]) => { const y = net.answer([a, b]); return `<span class="${y === a + b ? '' : 'bad'}">${a}+${b}=${y}</span>`; }).join('');
  const draw = () => say('#sum-v', `<h3>Old sums: <b>${net.right(ONES)} of ${ONES.length}</b> right</h3><div class="facts">${tiles(ONES)}</div><h3>New sums: <b>${net.right(TWOS)} of ${TWOS.length}</b> right</h3><div class="facts">${tiles(TWOS)}</div>`);
  const go = (mix) => { fresh(); draw(); say('#sum-note', ''); play('sums', 40, 130, () => net.pass(mix ? [...TWOS, ...ONES] : TWOS), draw, () => say('#sum-note', mix
    ? `It learned the new sums and kept <b>${net.right(ONES)} of ${ONES.length}</b> old ones. A little practice protected them.`
    : `It learned the new sums and kept only <b>${net.right(ONES)} of ${ONES.length}</b> old ones. Nobody told it to forget. The same connections were reused.`)); };
  fresh(); draw(); say('#sum-note', 'Red tiles are wrong answers. It hasn’t been taught the new sums yet.');
  $('#sum-new').onclick = () => go(false); $('#sum-mix').onclick = () => go(true);
}

// ---- the toy
{
  const parts = { squeak: ['The yellow tube', 'Squeak!'], light: ['The blue tube', 'The far end lights up.'], music: ['The yellow pad', 'It plays notes.'], mirror: ['The black tubes', 'A reversed image of your own face.'] };
  const shape = {
    squeak: '<rect x="40" y="70" width="170" height="52" rx="26" fill="#7a4fa3"/><rect class="move" x="180" y="80" width="80" height="32" rx="16" fill="#d9a520"/>',
    light: '<rect x="300" y="40" width="190" height="40" rx="20" fill="var(--two)"/><circle class="glow" cx="470" cy="60" r="14" fill="var(--dark)"/>',
    music: '<rect x="320" y="115" width="130" height="78" rx="6" fill="#d9a520"/><path d="M345 154h80M345 138h80M345 170h80" stroke="#14201b" stroke-width="2"/>',
    mirror: '<rect x="540" y="60" width="72" height="120" rx="14" fill="#14201b" stroke="var(--line-strong)"/><rect x="618" y="60" width="72" height="120" rx="14" fill="#14201b" stroke="var(--line-strong)"/><circle class="glow" cx="615" cy="120" r="20" fill="#4b5650"/>',
  };
  say('#toy-v', `<svg viewBox="0 0 730 230"><rect x="2" y="10" width="726" height="210" rx="10" fill="var(--bg)" stroke="var(--line)"/>${Object.keys(parts).map((k) => `<g class="part" data-k="${k}" role="button" tabindex="0" aria-label="${parts[k][0]}">${shape[k]}</g>`).join('')}</svg>`);
  const found = new Set();
  const press = (g) => {
    const k = g.dataset.k; found.add(k);
    const m = $('.move', g), l = $('.glow', g); if (m) m.setAttribute('x', '200'); if (l) l.setAttribute('fill', '#f2c94c');
    say('#toy-note', `<b>${parts[k][1]}</b> ${found.size} of 4 found${found.size === 4 ? '. Nobody told you to stop at one.' : ''}`);
  };
  $('#toy-v').onclick = (e) => { const g = e.target.closest('.part'); if (g) press(g); };
  $('#toy-v').onkeydown = (e) => { const g = e.target.closest('.part'); if (g && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); press(g); } };
  $('#toy-q').onclick = (e) => {
    const b = e.target.closest('button'); if (!b || !$('#toy-r').hidden) return;
    document.querySelectorAll('#toy-q button').forEach((x) => { x.setAttribute('aria-pressed', x === b); x.disabled = x !== b; });
    const row = (n, v, k) => bar(n, v / 3 * 100, v.toFixed(2), k);
    say('#toy-r', `<p class="note"><b>${b.dataset.k === 'n' ? 'You called it.' : 'It was the other way round.'}</b> Average found, out of the three that nobody showed them:</p>${row('Taught: “this is how my toy works”', .72)}${row('Saw an adult find it by accident', 1.2, 'blue')}${row('The teaching was interrupted', 1.3, 'blue')}${row('Shown nothing', 1.15, 'blue')}`);
    $('#toy-r').hidden = false;
  };
}

// ---- driver and passenger
{
  const r = $('#ride-r'); let t = new Tandem({ seed: seed() });
  const draw = () => {
    const W = wide('#ride-v'), H = 150, n = t.truth.length, u = W / n;
    const side = (v, name, c, y) => `<text class="strong" x="0" y="${y + 14}">${name}</text>` + v.map((b, i) => {
      const h = Math.min(1.25, Math.max(0, b)) / 1.25 * (H - 40), gap = W < 500 ? 5 : 10, bw = u - 2 * gap, x = i * u + gap, base = y + H - 8, line = base - t.truth[i] / 1.25 * (H - 40);
      return `<rect x="${x}" y="${base - h}" width="${bw}" height="${h}" fill="var(--${c})" opacity="${i === t.best(v) ? 1 : .38}"/><line x1="${x - 3}" x2="${x + bw + 3}" y1="${line}" y2="${line}" stroke="var(--text)" stroke-width="2.5"/>${i === t.best(v) ? `<text class="strong" x="${x + bw / 2}" y="${base + 20}" text-anchor="middle">Pick</text>` : ''}`;
    }).join('');
    say('#ride-v', `<svg viewBox="0 0 ${W} ${2 * H + 52}" role="img" aria-label="Beliefs of the driver and the passenger about eight doors">${side(t.driver, 'Driver', 'two', 0)}${side(t.rider, 'Passenger', 'one', H + 30)}</svg>`);
  };
  const label = () => { $('#ride-o').textContent = +r.value ? pct(+r.value) + ' of turns' : 'Never'; };
  r.oninput = label; label(); redraw(draw);
  $('#ride-go').onclick = () => {
    const own = +r.value; t = new Tandem({ own, seed: seed() }); say('#ride-note', '');
    play('ride', 60, 70, () => t.step(), draw, () => {
      let d = 0, p = 0; for (let i = 0; i < 300; i++) { const x = new Tandem({ own, seed: seed() }); for (let k = 0; k < 60; k++) x.step(); d += x.result(x.driver); p += x.result(x.rider); }
      say('#ride-note', `Each now picks its favourite door alone. Over 300 pairs, the driver’s pick is worth <b>${pct(d / 300)}</b> of the best prize, and the passenger’s <b>${pct(p / 300)}</b>. ${own ? 'A few choices of its own were enough to correct it.' : 'Look for a tall red bar far above its line. That is a mistake it never got to test.'}`);
    });
  };
}

// ---- retrieval practice
{
  const a = $('#rk-a'), b = $('#rk-b');
  const label = () => { $('#rk-ao').textContent = `${a.value}%`; $('#rk-bo').textContent = `${b.value}%`; };
  a.oninput = b.oninput = label; label();
  $('#rk-go').onclick = () => {
    a.disabled = b.disabled = true; $('#rk-go').hidden = true;
    const chart = () => {
    const W = wide('#rk-v'), small = W < 500, A = [81, 54, 42], B = [75, 68, 56], X = small ? [28, W * .42, W * .8] : [60, 300, 560], y = (v) => 230 - v * 2.2;
    const line = (v, c, d) => `<path d="M${v.map((q, i) => `${X[i]} ${y(q)}`).join('L')}" fill="none" stroke="var(--${c})" stroke-width="3"/>${v.map((q, i) => `<circle cx="${X[i]}" cy="${y(q)}" r="5.5" fill="var(--${c})"/><text class="strong" x="${X[i]}" y="${y(q) + d[i]}" text-anchor="middle">${i < 2 ? `${q}%` : ''}</text>`).join('')}`;
    const guess = (v, c) => `<circle cx="${X[2]}" cy="${y(v)}" r="8" fill="none" stroke="var(--${c})" stroke-width="2" stroke-dasharray="3 3"/>`;
    say('#rk-v', `<svg viewBox="0 0 ${W} 270" role="img" aria-label="Recall after five minutes, two days and a week" style="margin-top:28px"><line x1="10" x2="${X[2] + 20}" y1="230" y2="230" stroke="var(--line-strong)"/>${line(A, 'one', [-12, 24, 24])}${line(B, 'two', [24, -12, -12])}${guess(+a.value, 'one')}${guess(+b.value, 'two')}<text class="strong" x="${X[2] + 16}" y="${y(42) + 5}">42%${small ? '' : ' read it twice'}</text><text class="strong" x="${X[2] + 16}" y="${y(56) + 5}">56%${small ? '' : ' tested themselves'}</text>${['5 minutes', '2 days', '1 week'].map((s, i) => `<text x="${X[i]}" y="256" text-anchor="middle">${s}</text>`).join('')}</svg>`);
    };
    redraw(chart);
    const right = +b.value > +a.value;
    say('#rk-note', `<b>${right ? 'You had the right group ahead.' : 'Most of us would expect rereading to win.'}</b> Red read it twice, blue tested themselves, and the dashed rings are your guesses. The blue group saw the text only once.`);
  };
}
