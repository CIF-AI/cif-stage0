import { Learner, average, Grower, Wanderer, isStatic, Practiser, Raised, waysWorld } from './sim.js';
const $ = (s, e = document) => e.querySelector(s);
const pct = (x) => `${Math.round(x * 100)}%`;
history.scrollRestoration = 'manual'; // a return visit starts with the recall questions
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const newSeed = () => crypto.getRandomValues(new Uint32Array(1))[0];

// ---- boards: every square is four wedges, one per button
function board(el, size, colour) {
  const u = 60, g = 2, NS = 'http://www.w3.org/2000/svg';
  el.classList.add(colour);
  let html = '';
  for (let s = 0; s < size * size; s++) {
    const x = (s % size) * u + g, y = Math.floor(s / size) * u + g, w = u - 2 * g, m = w / 2, k = 1.2;
    const at = (a, b) => `${x + a},${y + b}`;
    html += `<path class="w" d="M${at(k * 2, 0)}L${at(w - k * 2, 0)}L${at(m, m - k * 2)}Z"/>`
      + `<path class="w" d="M${at(k * 2, w)}L${at(w - k * 2, w)}L${at(m, m + k * 2)}Z"/>`
      + `<path class="w" d="M${at(0, k * 2)}L${at(0, w - k * 2)}L${at(m - k * 2, m)}Z"/>`
      + `<path class="w" d="M${at(w, k * 2)}L${at(w, w - k * 2)}L${at(m + k * 2, m)}Z"/>`;
  }
  el.innerHTML = `<svg viewBox="0 0 ${size * u} ${size * u}" role="img"><title></title>${html}<circle class="dot" r="13"/></svg>`;
  const wedges = el.querySelectorAll('.w'), dot = $('.dot', el), title = $('title', el);
  return (l) => {
    wedges.forEach((w, i) => w.classList.toggle('on', l.knows(i >> 2, i & 3)));
    dot.style.transform = `translate(${(l.square % size) * u + u / 2}px,${Math.floor(l.square / size) * u + u / 2}px)`;
    title.textContent = `Board with ${l.known()} of ${l.total()} wedges lit`;
  };
}

// ---- 1. you are the dot
{
  const you = new Learner({ seed: newSeed() }), draw = board($('#play-board'), 5, 'gold-b');
  const note = $('#play-note'), pad = $('.pad');
  let repeats = 0;
  draw(you);
  const press = (b) => {
    const knew = you.knows(you.square, b), { from, to } = you.press(b);
    draw(you);
    $('#play-known').textContent = you.known();
    repeats = knew ? repeats + 1 : 0;
    if (repeats >= 3) note.textContent = 'You were right about all of those, and learned nothing from them. Remember that feeling.';
    else if (knew) note.textContent = 'You already knew that one.';
    else if (from === to) note.textContent = 'A wall. That is worth knowing too.';
    else if (you.steps > 12) note.textContent = 'New. Now try going back and forth between two squares.';
    else note.textContent = 'New. One more wedge lit.';
  };
  pad.addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) press(+b.dataset.b); });
  pad.addEventListener('keydown', (e) => {
    const b = { ArrowUp: 0, ArrowDown: 1, ArrowLeft: 2, ArrowRight: 3 }[e.key];
    if (b !== undefined) { e.preventDefault(); press(b); }
  });
}

// ---- 2. the race
{
  const LAST = 5000;
  let guess = null, run = 0;
  const ask = $('#race-ask'), box = $('#race'), after = $('#race-after'), again = $('#race-again');
  const stat = (el, l) => { el.innerHTML = `<dt>Recent guesses right</dt><dd>${pct(l.recentScore())}</dd><dt>Whole world known</dt><dd>${pct(l.exam())}</dd>`; };

  function chart(points) {
    const W = Math.max(320, $('#race-chart').clientWidth || 820), H = 230, L = 44, R = 112, T = 12, B = 30;
    const x = (s) => L + (s / LAST) * (W - L - R), y = (v) => T + (1 - v) * (H - T - B);
    const line = (i) => points.map((p, k) => `${k ? 'L' : 'M'}${x(p[0]).toFixed(1)} ${y(p[i]).toFixed(1)}`).join('');
    const end = points[points.length - 1];
    const ticks = W < 500 ? [0, 5000] : [0, 2500, 5000];
    let ya = y(end[1]), yb = y(end[2]);
    if (Math.abs(ya - yb) < 18) { const m = (ya + yb) / 2; const s = ya >= yb ? 9 : -9; ya = m + s; yb = m - s; }
    $('#race-chart').innerHTML = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="After ${end[0]} steps: prefers the familiar ${pct(end[1])}, random ${pct(end[2])}">`
      + [0, .5, 1].map((v) => `<line class="grid" x1="${L}" x2="${W - R}" y1="${y(v)}" y2="${y(v)}"/><text x="${L - 8}" y="${y(v) + 4}" text-anchor="end">${pct(v)}</text>`).join('')
      + ticks.map((s) => `<text x="${x(s)}" y="${H - 6}" text-anchor="middle">${s.toLocaleString('en')}${s === 5000 ? ' steps' : ''}</text>`).join('')
      + `<path class="ln" stroke="var(--two)" d="${line(2)}"/><path class="ln" stroke="var(--one)" d="${line(1)}"/>`
      + `<text class="end" x="${x(end[0]) + 10}" y="${ya + 4}">Familiar ${pct(end[1])}</text><text class="end" x="${x(end[0]) + 10}" y="${yb + 4}">Random ${pct(end[2])}</text>`
      + `<g class="tip"></g></svg>`;
    const svg = $('#race-chart svg'), tip = $('.tip', svg);
    svg.onpointermove = (e) => {
      const r = svg.getBoundingClientRect(), s = ((e.clientX - r.left) / r.width * W - L) / (W - L - R) * LAST;
      const p = points.reduce((a, b) => (Math.abs(b[0] - s) < Math.abs(a[0] - s) ? b : a));
      const flip = x(p[0]) > W / 2 ? -1 : 1;
      tip.innerHTML = `<line class="grid" style="stroke:var(--line-strong)" x1="${x(p[0])}" x2="${x(p[0])}" y1="${T}" y2="${H - B}"/>`
        + `<text class="end" x="${x(p[0]) + 8 * flip}" y="${y(.3)}" text-anchor="${flip > 0 ? 'start' : 'end'}">Step ${p[0].toLocaleString('en')}: familiar ${pct(p[1])}, random ${pct(p[2])}</text>`;
    };
    svg.onpointerleave = () => { tip.innerHTML = ''; };
  }

  function start() {
    const me = ++run, seed = newSeed();
    const a = new Learner({ seed }), b = new Learner({ seed, pull: 0 });
    const drawA = board($('#race-a'), 5, 'gold-b'), drawB = board($('#race-b'), 5, 'blue-b');
    const points = [[0, 0, 0]];
    box.hidden = false; again.hidden = true; after.innerHTML = '';
    const show = () => { drawA(a); drawB(b); stat($('#stat-a'), a); stat($('#stat-b'), b); chart([...points, [a.steps, a.exam(), b.exam()]]); };
    const advance = (n) => { for (let i = 0; i < n && a.steps < LAST; i++) { a.step(); b.step(); if (a.steps % 25 === 0) points.push([a.steps, a.exam(), b.exam()]); } };
    const finish = () => {
      const gap = b.known() - a.known();
      const places = new Set(); for (let i = 0; i < 200; i++) { places.add(a.square); a.step(); }
      const truth = gap > 2 ? 'random' : gap < -2 ? 'familiar' : 'same';
      after.innerHTML = `<p><strong>${guess === truth ? 'You called it.' : 'Not what you predicted, which makes it worth remembering.'}</strong> The dot that prefers the familiar now ${places.size === 1 ? 'sits on one square, pushing against the wall' : `moves between just ${places.size} squares`}. ${gap > 0 ? `It knows ${gap} fewer things than the other, and nothing it sees will ever tell it so.` : 'This time it learned as much as the other, which is rare. Run it again.'}</p>`
        + '<p>Its recent score only covers what it chose to do. That is the trap: <strong>a learner that picks its own test will pass it.</strong></p>';
      again.hidden = false;
    };
    if (calm) { advance(LAST); show(); finish(); return; }
    const t0 = performance.now(), LONG = 11000;
    const frame = (now) => {
      if (me !== run) return;
      const t = Math.min(1, (now - t0) / LONG);
      const target = Math.ceil(LAST * t ** 2.6);
      box.classList.toggle('fast', target - a.steps > 2);
      if (target > a.steps) { advance(target - a.steps); show(); }
      if (t < 1) requestAnimationFrame(frame); else finish();
    };
    show(); requestAnimationFrame(frame);
  }
  ask.addEventListener('click', (e) => {
    const b = e.target.closest('button'); if (!b || guess) return;
    guess = b.dataset.g;
    ask.querySelectorAll('button').forEach((x) => { x.setAttribute('aria-pressed', x === b); x.disabled = x !== b; });
    start();
  });
  again.addEventListener('click', start);
}

// ---- bars
const bar = (name, v, kind = '', small = '') => `<div class="row"><div class="top"><span>${name}</span><b>${v}%</b></div><div class="track"><div class="fill ${kind}" style="width:${v}%"></div></div>${small ? `<small>${small}</small>` : ''}</div>`;

// ---- 3. the lab
{
  const form = $('#lab-form'), out = $('#lab-out');
  out.innerHTML = bar('Recent guesses right', 0, 'base') + bar('Whole world known', 0);
  const rows = out.querySelectorAll('.row');
  const set = (r, v) => { $('b', r).textContent = pct(v); $('.fill', r).style.width = pct(v); };
  const done = (id, text) => { const li = $(`#tasks [data-t=${id}]`); if (!li.classList.contains('done')) { li.classList.add('done'); li.insertAdjacentHTML('beforeend', `<span>${text}</span>`); } };
  let timer;
  const go = () => {
    const pull = +form.pull.value, misfire = +form.misfire.value, settles = form.settles.checked, big = form.big.checked;
    $('#o-pull').textContent = pull === 0 ? 'No preference' : `${Math.abs(pull * 100).toFixed(0)}% ${pull > 0 ? 'familiar' : 'new'}`;
    $('#o-misfire').textContent = pct(misfire);
    clearTimeout(timer);
    timer = setTimeout(() => {
      const r = average({ pull, misfire, settles, size: big ? 8 : 5 }, 20, 5000, newSeed());
      set(rows[0], r.recent); set(rows[1], r.exam);
      if (pull === 1 && r.exam > .995) done('a', 'Stop it settling. Liking the familiar is not enough to trap it. Liking it and settling is.');
      if (r.recent - r.exam > .4) done('b', 'A bigger world leaves more to miss, and the dot feels just as sure.');
      if (pull === 1 && settles && misfire === .5) done('c', 'They don’t. Accidents move it around, but it still avoids the buttons it hasn’t tried.');
    }, 120);
  };
  form.addEventListener('input', go); form.addEventListener('submit', (e) => e.preventDefault());
  go();
}

// ---- 4 and 5. results from the real runs (audit/results.md, audit/results-neural.md)
$('#abilities').innerHTML = bar('Complete learner', 77, 'base')
  + bar('Can’t tell squares apart', 7, '', 'Nothing to attach a memory to.')
  + bar('Can’t remember', 0, '', 'True by definition, so it proves little.')
  + bar('Trusts only the last thing that happened', 65, '', 'With one button in five at risk of misfiring. Going by what usually happens gets 76%.')
  + bar('Can’t separate itself from another moving dot', 67, '', 'After 1,000 steps. Ignoring the other dot gets 99%.')
  + bar('No love of the familiar', 100, '', 'Removing it helps.');
$('#network').innerHTML = bar('Presses at random', 100, 'blue')
  + bar('Prefers what it is sure of', 91, '', 'The failed prediction. We had said 90% or less.')
  + bar('Same, but it can apply lessons to new squares', 99)
  + bar('Same, but it never revisits old memories', 17, '', 'Its recent guesses were still right 99.6% of the time.');

// ---- 6. the parent (audit/results-parent.md, corrected worlds)
{
  const pair = (name, home, alone, small) => `<div class="row pair"><div class="top"><span>${name}</span><span>${home}%, then <b>${alone}%</b></span></div><div class="track"><div class="fill base" style="width:${home}%"></div></div><div class="track"><div class="fill" style="width:${alone}%"></div></div><small>${small}</small></div>`;
  $('#parent').innerHTML = '<div class="legend"><span><i class="key base"></i>Just before the parent leaves</span><span><i class="key gold"></i>Later, alone in a new world</span></div>'
    + pair('No parent', 48, 50, 'Some found curiosity by themselves. Others stayed stuck.')
    + pair('Stepped in only when it was stuck', 79, 44, 'Knew far more while helped, and a little less than with no parent afterwards.')
    + pair('Led half the time, then slowly let go', 42, 20, 'Our favourite to win.')
    + pair('Led half the time until the day it left', 85, 19, 'The best while the parent was there.');
  const ask = $('#parent-ask');
  ask.onclick = (e) => {
    const b = e.target.closest('button'); if (!b) return;
    ask.querySelectorAll('button').forEach((x) => { x.setAttribute('aria-pressed', x === b); x.disabled = x !== b; });
    $('#parent-verdict').innerHTML = b.dataset.g === 'stuck' ? '<strong>You called it, and we didn’t.</strong>' : '<strong>That was our guess too.</strong>';
    $('#parent-after').hidden = false; $('#parent-verdict').focus();
    ask.onclick = null;
  };
}

// ---- 6b. a new ability (audit/results-progress.md)
{
  const HALF = 5000, ALL = 2 * HALF, go = $('#new-go'), note = $('#new-note');
  let a, b, points, stage = 0, run = 0;
  const draw = () => {
    const W = Math.max(260, $('#new-chart').clientWidth || 760), H = W < 500 ? 220 : 260, L = 40, R = 14, T = 12, B = 28;
    const x = (s) => L + s / ALL * (W - L - R), y = (v) => T + (1 - v / 512) * (H - T - B);
    const line = (i, c) => `<path class="ln" stroke="var(--${c})" stroke-width="2.5" d="${points.map((p, k) => `${k ? 'L' : 'M'}${x(p[0]).toFixed(1)} ${y(p[i]).toFixed(1)}`).join('')}"/>`;
    const end = points[points.length - 1], put = (i) => (end[0] ? `<text class="strong" x="${Math.min(x(end[0]), W - R) - 6}" y="${y(end[i]) - 8}" text-anchor="end">${end[i]}</text>` : '');
    $('#new-chart').innerHTML = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="Things known after ${end[0]} steps: progress seeker ${end[1]}, familiar seeker ${end[2]}">${[0, 256, 512].map((v) => `<line class="grid" x1="${L}" x2="${W - R}" y1="${y(v)}" y2="${y(v)}"/><text x="${L - 8}" y="${y(v) + 5}" text-anchor="end">${v}</text>`).join('')}`
      + `${stage > 1 ? `<line x1="${x(HALF)}" x2="${x(HALF)}" y1="${T}" y2="${H - B}" stroke="var(--line-strong)" stroke-dasharray="4 4"/><text x="${x(HALF) + 8}" y="${H - B - 10}">It can jump</text>` : ''}<text x="${L}" y="${H - 6}">Start</text><text x="${W - R}" y="${H - 6}" text-anchor="end">10,000 steps</text>${line(2, 'one')}${line(1, 'two')}${put(1)}${put(2)}</svg>`;
  };
  const fresh = () => { const seed = newSeed(); a = new Grower('progress', seed); b = new Grower('familiar', seed); points = [[0, 0, 0]]; };
  const until = (last, done) => {
    const me = ++run, from = a.steps, t0 = performance.now(); go.hidden = true;
    const to = (n) => { while (a.steps < n) { a.step(); b.step(); if (a.steps % 50 === 0) points.push([a.steps, a.known, b.known]); } };
    if (calm) { to(last); draw(); done(); return; }
    const frame = (now) => {
      if (me !== run) return;
      const t = Math.min(1, (now - t0) / 4500); to(from + Math.round((last - from) * t ** 1.7)); draw();
      if (t < 1) requestAnimationFrame(frame); else done();
    };
    requestAnimationFrame(frame);
  };
  const ready = (text, html) => { go.textContent = text; go.hidden = false; note.innerHTML = html; };
  go.onclick = () => {
    if (stage === 0 || stage === 3) {
      fresh(); stage = 1; note.textContent = '';
      until(HALF, () => { stage = 2; ready('Give both dots a new ability', 'Both lines are flat. Which dot will use a new ability? Say your guess, then press. They will be able to jump two squares, but nobody tells them.'); });
    } else {
      a.buttons = b.buttons = 8; note.textContent = '';
      until(ALL, () => { stage = 3; ready('Run it again in a new world', `One knows <b>${a.known}</b> of 512 things. The other still knows <b>${b.known}</b>, and ${b.fresh ? `tried the new buttons ${b.fresh} times` : 'never pressed a new button once'}.`); $('#new-after').hidden = false; });
    }
  };
  fresh(); draw(); addEventListener('resize', draw);
}

// ---- 6c. static (audit/results-noise.md)
{
  const KINDS = ['random', 'new', 'surprise', 'progress'], ALL = 5000, go = $('#tv-go'), note = $('#tv-note');
  const cells = KINDS.map((k) => $(`#tv-${k}`));
  let dots, run = 0;
  const css = (v) => getComputedStyle(document.documentElement).getPropertyValue(v).trim();
  const draw = () => {
    const on = css('--two'), off = css('--dark'), dot = css('--one'), ring = css('--surface');
    dots.forEach((d, i) => {
      const c = $('canvas', cells[i]), x = c.getContext('2d'), u = c.width / 8;
      x.clearRect(0, 0, c.width, c.width);
      for (let s = 0; s < 64; s++) {
        const left = (s % 8) * u, top = (s >> 3) * u;
        if (isStatic(s)) {
          for (let j = 0; j < 16; j++) { const g = 70 + Math.random() * 150; x.fillStyle = `rgb(${g},${g},${g})`; x.fillRect(left + (j % 4) * u / 4, top + (j >> 2) * u / 4, u / 4, u / 4); }
          continue;
        }
        x.globalAlpha = 1; x.fillStyle = off; x.fillRect(left + 1, top + 1, u - 2, u - 2);
        x.globalAlpha = [0, 1, 2, 3].filter((b) => d.tries[s * 4 + b]).length / 4; x.fillStyle = on; x.fillRect(left + 1, top + 1, u - 2, u - 2);
        x.globalAlpha = 1;
      }
      x.beginPath(); x.arc((d.square % 8 + .5) * u, ((d.square >> 3) + .5) * u, u * .36, 0, 7); x.fillStyle = dot; x.fill(); x.lineWidth = u * .1; x.strokeStyle = ring; x.stroke();
      $('.tv-k', cells[i]).textContent = d.known; $('.tv-s', cells[i]).textContent = d.steps ? pct(d.inside / d.steps) : '0%';
    });
    $('#tv-steps').textContent = dots[0].steps.toLocaleString('en-GB');
  };
  const fresh = () => { dots = KINDS.map((k) => new Wanderer(k, newSeed())); };
  go.onclick = () => {
    const me = ++run, t0 = performance.now(), ms = 14000;
    fresh(); go.hidden = true; note.textContent = 'Darker blue means more is known there. Watch who goes back to the static.';
    const to = (n) => dots.forEach((d) => { while (d.steps < n) d.step(); });
    const done = () => {
      go.textContent = 'Run it again'; go.hidden = false; $('#tv-after').hidden = false;
      note.innerHTML = `The surprise seeker spent <b>${pct(dots[2].inside / ALL)}</b> of its time in the static. The dot seeking the least tried spent <b>${pct(dots[1].inside / ALL)}</b> there.`;
    };
    if (calm) { to(ALL); draw(); done(); return; }
    const frame = (now) => {
      if (me !== run) return;
      const t = Math.min(1, (now - t0) / ms); to(Math.round(ALL * t ** 2.2)); draw();
      if (t < 1) requestAnimationFrame(frame); else done();
    };
    requestAnimationFrame(frame);
  };
  fresh(); draw(); new MutationObserver(draw).observe(document.documentElement, { attributes: true });
}

// ---- 6d. practice (audit/results-practice.md)
{
  const KINDS = ['least', 'surprise', 'better', 'mindset'], ALL = 5000, go = $('#pr-go'), note = $('#pr-note');
  const cells = KINDS.map((k) => $(`#pr-${k}`));
  let dots, run = 0;
  const css = (v) => getComputedStyle(document.documentElement).getPropertyValue(v).trim();
  const draw = () => {
    const on = css('--two'), off = css('--dark'), dot = css('--one'), ring = css('--surface'), ink = css('--text');
    dots.forEach((d, i) => {
      const c = $('canvas', cells[i]), x = c.getContext('2d'), u = c.width / 8;
      x.clearRect(0, 0, c.width, c.width);
      for (let t = 0; t < 16; t++) {
        const left = (t % 4) * 2 * u, top = (t >> 2) * 2 * u, w = 2 * u;
        if (d.kinds[t] === 3) {
          for (let j = 0; j < 64; j++) { const g = 70 + Math.random() * 150; x.fillStyle = `rgb(${g},${g},${g})`; x.fillRect(left + (j % 8) * w / 8, top + (j >> 3) * w / 8, w / 8, w / 8); }
          continue;
        }
        x.fillStyle = off; x.fillRect(left + 2, top + 2, w - 4, w - 4);
        x.globalAlpha = d.skill(t); x.fillStyle = on; x.fillRect(left + 2, top + 2, w - 4, w - 4); x.globalAlpha = 1;
        if (d.kinds[t] === 2) { x.strokeStyle = dot; x.lineWidth = 5; x.strokeRect(left + 6, top + 6, w - 12, w - 12); }
      }
      x.beginPath(); x.arc((d.square % 8 + .5) * u, ((d.square >> 3) + .5) * u, u * .4, 0, 7); x.fillStyle = d.spell ? ink : dot; x.fill(); x.lineWidth = u * .12; x.strokeStyle = ring; x.stroke();
      $('.pr-k', cells[i]).textContent = pct(d.mean()); $('.pr-s', cells[i]).textContent = pct(d.mean(2));
    });
    $('#pr-steps').textContent = dots[0].steps.toLocaleString('en-GB');
  };
  const fresh = () => {
    const kinds = Array.from({ length: 16 }, (_, i) => i >> 2);
    for (let i = 15; i; i--) { const j = Math.floor(Math.random() * (i + 1)); [kinds[i], kinds[j]] = [kinds[j], kinds[i]]; }
    dots = KINDS.map((k) => new Practiser(k, newSeed(), kinds));
  };
  go.onclick = () => {
    const me = ++run, t0 = performance.now(), ms = 16000;
    fresh(); go.hidden = true; note.textContent = 'Watch the outlined squares. The last dot turns dark when it changes its mindset.';
    const to = (n) => dots.forEach((d) => { while (d.steps < n) d.step(); });
    const done = () => {
      go.textContent = 'Run it again'; go.hidden = false; $('#pr-after').hidden = false;
      note.innerHTML = `On the slow starters, getting better alone reached <b>${pct(dots[2].mean(2))}</b>. With a change of mindset it reached <b>${pct(dots[3].mean(2))}</b>. One world can go either way, so run it a few times.`;
    };
    if (calm) { to(ALL); draw(); done(); return; }
    const frame = (now) => {
      if (me !== run) return;
      const t = Math.min(1, (now - t0) / ms); to(Math.round(ALL * t ** 1.5)); draw();
      if (t < 1) requestAnimationFrame(frame); else done();
    };
    requestAnimationFrame(frame);
  };
  fresh(); draw(); new MutationObserver(draw).observe(document.documentElement, { attributes: true });
}

// ---- 6e. another way (audit/results-another-way.md)
{
  const KINDS = [['soon', .5], ['her', 1.5], ['late', 5]], ALL = 20000, go = $('#aw-go'), note = $('#aw-note');
  const cells = KINDS.map(([k]) => $(`#aw-${k}`)), picks = [...document.querySelectorAll('#aw-kept button')];
  const nice = (n) => n.toLocaleString('en-GB');
  let kids, run = 0, kept = .5;
  const css = (v) => getComputedStyle(document.documentElement).getPropertyValue(v).trim();
  const draw = () => {
    const on = css('--two'), off = css('--dark'), dot = css('--one'), ring = css('--surface');
    kids.forEach((d, i) => {
      const c = $('canvas', cells[i]), x = c.getContext('2d'), u = c.width / 8, w = 2 * u;
      x.clearRect(0, 0, c.width, c.width);
      d.skills.forEach((k, t) => {
        const left = (t % 4) * w, top = (t >> 2) * w;
        x.fillStyle = off; x.fillRect(left + 2, top + 2, w - 4, w - 4);
        x.globalAlpha = k.best; x.fillStyle = on; x.fillRect(left + 2, top + 2, w - 4, w - 4); x.globalAlpha = 1;
        if (k.slow) { x.strokeStyle = dot; x.lineWidth = 5; x.strokeRect(left + 6, top + 6, w - 12, w - 12); }
        for (let j = 0; j < 3; j++) { x.beginPath(); x.arc(left + w / 2 + (j - 1) * 19, top + w - 21, 6.5, 0, 7); x.fillStyle = ring; x.globalAlpha = k.way === j ? 1 : .35; x.fill(); x.globalAlpha = 1; }
      });
      x.beginPath(); x.arc((d.square % 8 + .5) * u, ((d.square >> 3) + .5) * u, u * .4, 0, 7); x.fillStyle = dot; x.fill(); x.lineWidth = u * .12; x.strokeStyle = ring; x.stroke();
      $('.aw-k', cells[i]).textContent = pct(d.mean());
      $('.aw-s', cells[i]).textContent = d.reached ? nice(d.reached) : d.steps >= ALL ? 'never' : 'not yet';
    });
    $('#aw-steps').textContent = nice(kids[0].steps);
  };
  const fresh = () => { const world = waysWorld(Math.random); kids = KINDS.map(([, p]) => new Raised(p, kept, world, newSeed())); };
  picks.forEach((p) => { p.onclick = () => { if (go.hidden) return; kept = +p.dataset.k; picks.forEach((q) => q.setAttribute('aria-pressed', q === p)); fresh(); draw(); }; });
  go.onclick = () => {
    const me = ++run, t0 = performance.now(), ms = 16000;
    fresh(); go.hidden = true; picks.forEach((p) => { p.disabled = true; }); note.textContent = 'The three small dots on each tile are its three ways. The bright one is the way being tried now.';
    const to = (n) => kids.forEach((d) => { while (d.steps < n) d.step(); });
    const done = () => {
      go.textContent = 'Run it again'; go.hidden = false; picks.forEach((p) => { p.disabled = false; }); $('#aw-after').hidden = false;
      note.innerHTML = kept === 1 ? 'Nothing was lost by changing. Now try it with all the practice lost.' : `The impatient parent’s child ended at <b>${pct(kids[0].mean())}</b>. Now try it with all the practice kept.`;
    };
    if (calm) { to(ALL); draw(); done(); return; }
    const frame = (now) => {
      if (me !== run) return;
      const t = Math.min(1, (now - t0) / ms); to(Math.round(ALL * t ** 1.3)); draw();
      if (t < 1) requestAnimationFrame(frame); else done();
    };
    requestAnimationFrame(frame);
  };
  fresh(); draw(); new MutationObserver(draw).observe(document.documentElement, { attributes: true });
}

// ---- 6f. giving up (audit/results-giving-up.md)
{
  const KINDS = [['none', 0], ['after', .05], ['before', .5]], ALL = 20000, go = $('#gu-go'), note = $('#gu-note');
  const cells = KINDS.map(([k]) => $(`#gu-${k}`));
  let kids, run = 0;
  const css = (v) => getComputedStyle(document.documentElement).getPropertyValue(v).trim();
  const draw = () => {
    const on = css('--two'), off = css('--dark'), dot = css('--one'), ring = css('--surface');
    kids.forEach((d, i) => {
      const c = $('canvas', cells[i]), x = c.getContext('2d'), u = c.width / 8, w = 2 * u;
      x.clearRect(0, 0, c.width, c.width);
      d.skills.forEach((k, t) => {
        const left = (t % 4) * w, top = (t >> 2) * w;
        x.fillStyle = off; x.fillRect(left + 2, top + 2, w - 4, w - 4);
        x.globalAlpha = k.best; x.fillStyle = on; x.fillRect(left + 2, top + 2, w - 4, w - 4); x.globalAlpha = 1;
        x.fillStyle = ring; x.fillRect(left + 10, top + w - 22, w - 20, 12);
        x.fillStyle = dot; x.fillRect(left + 10, top + w - 22, (w - 20) * k.sure, 12);
      });
      x.beginPath(); x.arc((d.square % 8 + .5) * u, ((d.square >> 3) + .5) * u, u * .4, 0, 7); x.fillStyle = dot; x.fill(); x.lineWidth = u * .12; x.strokeStyle = ring; x.stroke();
      $('.gu-k', cells[i]).textContent = pct(d.mean()); $('.gu-s', cells[i]).textContent = d.wins;
    });
    $('#gu-steps').textContent = kids[0].steps.toLocaleString('en-GB');
  };
  const fresh = () => { const world = waysWorld(Math.random); kids = KINDS.map(([, under]) => new Raised(1.5, .5, world, newSeed(), { cost: .01, winsUnder: under })); };
  go.onclick = () => {
    const me = ++run, t0 = performance.now(), ms = 16000;
    fresh(); go.hidden = true; note.textContent = 'The bar on each tile is the child’s confidence in that skill. Watch what happens where it runs low.';
    const to = (n) => kids.forEach((d) => { while (d.steps < n) d.step(); });
    const done = () => {
      go.textContent = 'Run it again'; go.hidden = false; $('#gu-after-run').hidden = false;
      const lost = kids[0].skills.filter((k) => k.best < .5).length;
      note.innerHTML = `Skills left behind with no small wins: <b>${lost}</b> of 16. Stepping in before took <b>${kids[2].wins}</b> small wins out of 20,000 steps.`;
    };
    if (calm) { to(ALL); draw(); done(); return; }
    const frame = (now) => {
      if (me !== run) return;
      const t = Math.min(1, (now - t0) / ms); to(Math.round(ALL * t ** 1.3)); draw();
      if (t < 1) requestAnimationFrame(frame); else done();
    };
    requestAnimationFrame(frame);
  };
  fresh(); draw(); new MutationObserver(draw).observe(document.documentElement, { attributes: true });
}

// ---- 7. recall: answer from memory, then again after longer and longer gaps
{
  const CARDS = [
    ['two', '#h-race', 'The dot was right every time. How could it still know so little?', 'Its score only covered what it chose to do. It kept choosing what it already knew.'],
    ['trap', '#h-lab', 'Two things had to be true together for the dot to get stuck. What were they?', 'It preferred the familiar, and it settled into its habits. With either one missing, it learned everything.'],
    ['noise', '#h-lab', 'Did random accidents rescue the dot? Why, or why not?', 'No. They moved it to other squares, but it still avoided the buttons it hadn’t tried.'],
    ['five', '#h-abilities', 'The dot began with five abilities. What happened when we took away its love of the familiar?', 'It learned more: 100% of its world, up from 77%. So the claim that all five were needed was false.'],
    ['net', '#h-net', 'What did we get wrong about the neural network?', 'The size of the effect. We predicted a cost of at least 10 points and measured 8.8.'],
    ['stove', '#h-names', 'What is the hot stove effect?', 'You stop learning about whatever you avoid, so a wrong belief about it never gets corrected.'],
    ['agree', '#h-names', 'Two methods agree perfectly. What should you still ask?', 'How much of the world did either of them check? Both may have looked only in the same familiar place.'],
    ['forget', '#h-net', 'When did loving the familiar cost the network almost everything?', 'When it never revisited old memories. It ended up knowing 17%, and was still right about its recent guesses.'],
    ['parent', '#h-parent', 'Why did the child of a parent on a timetable do badly once it was alone?', 'The parent made the discoveries. The child’s own presses rarely taught it anything, so it never came to like the new.'],
    ['last', '#h-parent', 'We froze the child’s tastes. Which parent was best after it left?', 'None. Every child ended near 20%. Only curiosity had outlasted the parent.'],
    ['agree-fast', 'papers#march', 'Why can a group learn more when its people are slow to agree?', 'Slow learners keep their odd ideas long enough for the group to learn from the good ones.'],
    ['progress', 'papers#progress', 'Some researchers say a curious mind should chase neither the familiar nor the surprising. What, then? And did it work for our dot?', 'Whatever it is getting better at. It kept our dot out of the static, but it also gave up on slow starters.'],
    ['ride', 'papers#ride', 'Two learners get the same lessons, but only one chooses them. Why does the other do worse?', 'Its mistakes are never tried, so they are never corrected.'],
    ['giveup', '#h-gu', 'A child fails, loses confidence and tries less. Why is that so hard to undo?', 'Trying less means succeeding less, and success is what brings confidence back. Small wins worked when they came before the child stopped trying.'],
    ['wait', '#h-aw', 'You can’t tell if a child needs more time or another way. In our world, which mistake was safer, and when was the other one fine?', 'Waiting a bit too long. It only cost time. Changing too soon was fine only when the practice carried over to the next way.'],
    ['slow', '#h-pr', 'A dot practises whatever it is getting better at. Which skills does it give up on too early?', 'The slow starters. At first they show no improvement, so they look the same as the impossible ones.'],
    ['static', '#h-tv', 'One dot seeks surprise and one seeks what it has tried least. Which gets caught by TV static, and why?', 'The surprise seeker. Static never stops being surprising, but it does stop being untried.'],
    ['flat', '#h-new', 'Two dots have both stopped learning. How could you tell which one has finished and which one is stuck?', 'Give them something new. The one that had finished starts learning again. The stuck one never tries it.'],
    ['you', '#h-race', 'Where in your own life might you be picking your own test?', 'Only you can answer this one. Name one place, and one thing you could try there this week.'],
  ];
  const GAPS = [1, 3, 7, 21, 60], DAY = 864e5, KEY = 'dot-recall';
  let memory = {};
  try { memory = JSON.parse(localStorage.getItem(KEY)) || {}; } catch { /* storage is off: recall still works, without the schedule */ }
  const save = () => { try { localStorage.setItem(KEY, JSON.stringify(memory)); } catch { /* as above */ } };
  const back = Object.keys(memory).length > 0, now = Date.now();
  const shuffled = CARDS.map((c) => [Math.random(), c]).sort((a, b) => a[0] - b[0]).map((x) => x[1]);
  const due = shuffled.filter(([id]) => memory[id] && memory[id].due <= now), fresh = shuffled.filter(([id]) => !memory[id]);
  let deck = [...due, ...fresh].slice(0, 4);
  $('#recall-top').innerHTML = '<section class="recall" aria-labelledby="h-recall"><h2 id="h-recall"></h2><p id="recall-intro"></p><div id="card"></div></section>';
  $('#h-recall').textContent = !back ? 'What do you already know?' : deck.length ? 'Welcome back. What do you still remember?' : 'Nothing to recall today';
  const nextDue = () => { const d = Math.max(1, Math.ceil((Math.min(...Object.values(memory).map((m) => m.due)) - Date.now()) / DAY)); return d === 1 ? 'tomorrow' : `in ${d} days`; };
  $('#recall-intro').innerHTML = !deck.length ? 'You’re up to date. Wander wherever you like.'
    : 'Answer out loud or in your head before you look. Pulling an idea from memory helps it last longer than rereading does (<a href="https://journals.sagepub.com/doi/10.1111/j.1467-9280.2006.01693.x">Roediger and Karpicke, 2006</a>).';
  // The map: one circle per question, filled when it was last remembered.
  const chapterOf = (to) => (to[0] === '#' ? $(to).closest('.chapter').id : 'notes');
  const knows = (m) => m && (m.ok ?? m.level > 0);
  const map = () => document.querySelectorAll('.mem').forEach((el) => {
    const mine = CARDS.filter(([, to]) => chapterOf(to) === el.dataset.ch), got = mine.filter(([id]) => knows(memory[id])).length;
    el.innerHTML = `<span aria-hidden="true">${mine.map(([id]) => `<i class="${knows(memory[id]) ? 'on' : memory[id] ? 'miss' : ''}"></i>`).join('')}</span><small>${got} of ${mine.length} remembered</small>`;
  });
  map();
  const card = $('#card'); let i = 0, missed = [];
  const show = (focus) => {
    if (i >= deck.length) {
      card.innerHTML = Object.keys(memory).length ? `<p class="q" tabindex="-1">${missed.length ? `${missed.length} to work on. Go and replay ${missed.length === 1 ? 'it' : 'them'}:` : 'That’s all of them for now.'}</p>${missed.length ? `<ul class="replay">${missed.map(([, to, q]) => `<li><a href="${to}">${q}</a></li>`).join('')}</ul>` : ''}<p>The next question is ready ${nextDue()}. Each time you remember one, the gap before it returns gets longer.</p>` : '';
      if (focus) $('.q', card)?.focus();
      return;
    }
    const [id, , q, a] = deck[i];
    card.innerHTML = `<p class="note">${i + 1} of ${deck.length}</p><p class="q" tabindex="-1">${q}</p><button id="reveal">Show the answer</button>`;
    if (focus) $('.q', card).focus();
    $('#reveal').onclick = () => {
      $('#reveal').outerHTML = `<p class="answer" tabindex="-1">${a}</p><div class="choices"><button data-ok="1">I had it</button><button data-ok="">Not quite</button></div>`;
      $('.answer', card).focus();
      $('.choices', card).onclick = (e) => {
        const b = e.target.closest('button'); if (!b) return;
        const ok = !!b.dataset.ok, level = ok ? Math.min((memory[id]?.level ?? -1) + 1, GAPS.length - 1) : 0;
        memory[id] = { level, due: Date.now() + GAPS[level] * DAY - DAY / 4, ok };
        if (!ok) missed.push(deck[i]);
        save(); map(); i++; show(true);
      };
    };
  };
  show(false);
}

// ---- 8. finding your way: the home page, one chapter at a time, and where you were last
{
  const home = $('#home'), chapters = [...document.querySelectorAll('.chapter')], KEY = 'dot-place';
  const title = (c) => $('h1', c).textContent;
  let last = null;
  try { last = localStorage.getItem(KEY); } catch { /* storage is off: no reminder */ }
  const place = chapters.find((c) => c.id === last);
  if (place) { const p = $('#carry-on'); p.hidden = false; p.innerHTML = `Carry on where you left off: <a href="#${place.id}">${title(place)}</a>`; }
  const go = (moved) => {
    const at = document.getElementById(location.hash.slice(1)), chapter = at?.closest('.chapter');
    home.hidden = !!chapter;
    chapters.forEach((c) => { c.hidden = c !== chapter; });
    document.title = chapter ? `${title(chapter)} · How learning works` : 'How learning works';
    if (chapter) {
      try { localStorage.setItem(KEY, chapter.id); } catch { /* as above */ }
      dispatchEvent(new Event('resize')); // charts measure themselves once they can be seen
    }
    const inside = chapter && at !== chapter, target = inside ? at.closest('section') : null;
    if (target) target.scrollIntoView(); else scrollTo(0, 0);
    if (moved) { const h = inside ? at : $('h1', chapter || home); h.tabIndex = -1; h.focus({ preventScroll: true }); }
  };
  addEventListener('hashchange', () => go(true));
  go(false);
}
