// Card packs and the builds you take with you. Packs cost pesos, and pesos only come from playing.
// The motion is the one made in Blender (packs/opening.js); the chances come from src/cards.rs, the same code that draws the cards.
'use strict';
window.makeCards = ({ W, C, $, el, store, json, say, shots, canvas, calm, changed }) => {
  const TIERS = ['Starter', 'Common', 'Uncommon', 'Rare', 'Epic', 'Legendary', 'Mythic', 'Secret'], COL = ['#d3b39c', '#dfe6d6', '#7ed957', '#37b9e0', '#c46bff', '#ffb52e', '#ff4f6e', '#7dffd8'], MAX = 25, SECRET = 7, STARS = 3;
  const lin = h => [1, 3, 5].map(i => (parseInt(h.slice(i, i + 2), 16) / 255) ** 2.2), all = C.towers.map((_, k) => k), kind = k => C.towers[k].tier, num = n => n.toLocaleString('en-US');
  // What is owned: build to 1, or 2 to 4 with gold stars. Older saves only had a list of builds.
  const own = new Map(), old = store.get('cards', null); const load = (k, v) => { if (C.towers[k] && v > 0) own.set(+k, Math.min(STARS + 1, Math.floor(v))); };
  if (old && typeof old === 'object') for (const k in old) load(k, old[k]); else for (const k of [].concat(store.get('own', []))) load(k, 1);
  for (const k of all) if (kind(k) === 0 && !own.has(k)) own.set(k, 1);
  const count = (v, d) => Number.isFinite(v) && v >= 0 ? Math.floor(v) : d;
  let pesos = count(store.get('pesos', null), C.price * 2), dry = store.get('dry2', [0, 0]), deck = store.get('deck', null), run = null, rich = false, free = false, loaded = false, crown = false; if (!Array.isArray(dry) || dry.length !== 2) dry = [0, 0]; dry = dry.map(x => count(x, 0));
  if (!Array.isArray(deck)) deck = all.filter(k => kind(k) === 0); deck = [...new Set(deck)].filter(k => own.has(k)).slice(0, MAX);
  if (!deck.length) deck = [0, 1];
  const keep = () => { store.set('cards', Object.fromEntries(own)); store.set('pesos', pesos); store.set('dry2', dry); store.set('deck', deck.filter(k => own.has(k))); changed(); };
  // The Rust side reads what is owned as text.
  const has = k => free || own.has(k), tell = play => say((play && crown ? all.map(k => k + ':' + (STARS + 1)) : [...own].map(e => e.join(':'))).join(',') + ';' + dry[0] + ';' + (loaded ? C.pity2 : dry[1]));
  const odds = () => { tell(); return json(W.odds()); }, left = () => C.towers.length - own.size, full = () => all.every(k => own.get(k) === STARS + 1), real = k => Math.max(0, (own.get(k) || 0) - 1), stars = k => crown ? STARS : real(k), secret = k => kind(k) === SECRET && !has(k);

  const copy = k => { const c = el('canvas', { width: 160, height: 160 }); c.getContext('2d').drawImage(shots[k], 0, 0); return c; };
  // A secret build shows only its outline until somebody finds it.
  function shape(k) {
    const c = el('canvas', { width: 160, height: 160 }), x = c.getContext('2d'), m = el('canvas', { width: 160, height: 160 }), y = m.getContext('2d'); y.drawImage(shots[k], 0, 0); y.globalCompositeOperation = 'source-in'; y.fillStyle = '#0a0308'; y.fillRect(0, 0, 160, 160);
    x.shadowColor = '#7dffd8'; x.shadowBlur = 9; x.drawImage(m, 0, 0); x.drawImage(m, 0, 0); x.shadowColor = '#000'; x.shadowBlur = 8; x.fillStyle = '#ffb52e'; x.font = '400 74px Anton, Impact, sans-serif'; x.textAlign = 'center'; x.textBaseline = 'middle'; x.fillText('?', 80, 86); return c;
  }
  // ---- the builds you take ----
  let tiles = [], chosen = -1;
  function lay() {
    tiles = all.slice().sort((a, b) => kind(a) - kind(b) || C.towers[a].cost - C.towers[b].cost).map(k => { const b = el('button', { onclick: () => pick(k) }); b.style.setProperty('--c', COL[kind(k)]); b.k = k; return b; });
    $('dgrid').replaceChildren(...tiles);
  }
  function pick(k) {
    if (has(k) && chosen === k || has(k) && !deck.includes(k) && deck.length < MAX) swap(k);
    chosen = k; draw();
  }
  function swap(k) { const i = deck.indexOf(k); if (i < 0) { if (deck.length < MAX) deck.push(k); } else if (deck.length > 1) deck.splice(i, 1); keep(); }
  const price = k => Math.round(C.towers[k].cost * (1 - .05 * stars(k)) / 5) * 5;
  function info() {
    const p = $('dinfo'); if (chosen < 0) return p.replaceChildren(el('p', { textContent: `Take up to ${MAX} builds into a run. Tap one to read about it.` }));
    const k = chosen, t = C.towers[k], have = has(k), inn = deck.includes(k), hid = secret(k), b = el('button', { textContent: !have ? 'In card packs' : inn ? 'Leave at home' : deck.length < MAX ? 'Take it' : `All ${MAX} spots are full`, disabled: !have || (inn ? deck.length < 2 : deck.length >= MAX), onclick() { swap(k); draw(); } });
    const h = el('b', { textContent: hid ? '???' : t.name }), s = el('small', { textContent: hid ? 'Secret' : `${TIERS[t.tier]}, $${price(k)}${stars(k) ? ', ' + '★'.repeat(stars(k)) : ''}` }); s.style.color = COL[t.tier];
    p.replaceChildren(el('div', {}, h, s, el('p', { textContent: hid ? 'Nobody knows what this one does until somebody pulls it. There is a 0.1% chance in every card.' : t.desc + (stars(k) ? ` Your stars add ${stars(k) * 5}% damage and take ${stars(k) * 5}% off the price.` : '') })), b);
  }
  function draw() {
    if (!tiles.length) lay();
    for (const b of tiles) {
      const k = b.k, state = secret(k) ? 'secret' : has(k) ? 'own' + stars(k) : 'locked';
      if (b.state !== state) { b.state = state; b.replaceChildren(secret(k) ? shape(k) : copy(k), el('span', { textContent: secret(k) ? '???' : C.towers[k].name }), el('u', { textContent: '★'.repeat(stars(k)) }), el('i')); b.setAttribute('aria-label', secret(k) ? 'Secret build, not found yet' : C.towers[k].name + (has(k) ? '' : ', locked')); }
      b.className = (has(k) ? '' : secret(k) ? 'mystery' : 'locked') + (k === chosen ? ' at' : ''); const i = deck.indexOf(k); b.setAttribute('aria-pressed', i >= 0); b.lastChild.textContent = i >= 0 ? '✓' : '';
    }
    $('dcount').textContent = `${deck.length} of ${MAX} packed, ${free ? all.length : own.size} of ${all.length} unlocked`; info();
  }
  $('ddone').onclick = () => { $('deck').hidden = true; };
  const openDeck = () => { draw(); $('deck').hidden = false; $('deck').scrollTop = 0; };

  // ---- the counter where packs are sold ----
  const cash = () => rich ? '∞' : num(pesos), able = () => (rich || pesos >= C.price) && !full();
  // What the Black Mirror bends: free packs, every build, a secret in each pack, all stars. None of it is saved.
  function bend(o) {
    rich = o.rich; loaded = o.loaded; crown = o.crown; if (free !== o.key) { free = o.key; if (!free) deck = deck.filter(k => own.has(k)); if (!deck.length) deck = [0, 1]; }
    for (const b of tiles) b.state = ''; if (!$('deck').hidden) draw(); if (!$('shop').hidden) shop(); changed();
  }
  function shop() {
    const o = odds(), can = able(), one = n => `${n} pack${n === 1 ? '' : 's'}`, e = C.pity - dry[0], z = C.pity2 - dry[1], hid = all.some(k => kind(k) === SECRET && !own.has(k)); $('spesos').textContent = cash();
    $('sodds').replaceChildren(el('tr', {}, el('th'), el('th', { textContent: 'Each card' }), el('th', { textContent: 'Last card' })), ...TIERS.slice(1).map((n, i) => { const r = el('tr', {}, el('th', {}, n, ...(i === 6 && hid ? [el('small', { textContent: ' 0.1% for each one' })] : [])), el('td', { textContent: o.card[i] + '%' }), el('td', { textContent: o.last[i] + '%' })); r.style.setProperty('--c', COL[i + 1]); return r; }));
    $('srule').textContent = full() ? 'You own every build in the game, with every star. Nothing left to open.' : `The last card is always rare or better. An epic or better is certain ${e <= 1 ? 'in your next pack' : `within ${one(e)}`}${hid ? `, and a secret one ${z <= 1 ? 'in your next pack' : `within ${one(z)}`}` : ''}. Those certain cards are always new builds while there are any. Every other card can be a duplicate, and a duplicate is a gold star: 5% more damage and 5% cheaper, up to three on each build. ${left()} builds left to find.`;
    $('sbuy').disabled = !can; $('sbuy').textContent = full() ? 'Collection complete' : `Open a pack, ${C.price} pesos`;
    $('sneed').textContent = rich ? 'Packs are free until you close the game. Your own pesos stay saved.' : !full() && !can ? `${C.price - pesos} more pesos to go. Every wave you hold pays some.` : 'Pesos only come from playing. They cannot be bought.';
  }
  const openShop = () => { shop(); $('shop').hidden = false; Sound.prep(); };
  $('sdone').onclick = () => { $('shop').hidden = true; };
  $('sdeck').onclick = () => { $('shop').hidden = true; openDeck(); };
  $('sbuy').onclick = buy;
  function buy() {
    if (run || !able()) return; tell();
    let r; try { r = json(W.open_pack(Math.random() * 4e9 >>> 0)); } catch (e) { console.error(e); return; }
    if (!rich) pesos -= C.price; dry = r.dry;
    for (const c of r.cards) { const [what, k] = c; if (what === 2) { if (!rich) pesos += C.refund; continue; } own.set(k, (own.get(k) || 0) + 1); c.push(real(k)); if (what === 0 && deck.length < MAX) deck.push(k); }
    keep(); begin(r.cards);
  }

  // ---- opening ----
  const O = window.OPENING, bitsBox = $('rbits'), g = bitsBox.getContext('2d'), touch = matchMedia('(pointer: coarse)').matches; let conf = [];
  const tier = c => c[0] === 2 ? c[1] : kind(c[1]);
  const faces = [0, 1, 2].map(i => { const b = el('button', { className: 'face', onclick: () => flip(i) }); $('rcards').append(b); return b; });
  const later = (f, t) => { const r = run; if (!t) f(); else setTimeout(() => { if (run === r && r) f(); }, t); };
  function begin(cards) {
    Sound.start(); Sound.prep(); Sound.roll(1); run = { cards, f: calm ? O.frames - 1 : 0, open: calm, turn: [0, 0, 0], up: [0, 0, 0], tilt: [0, 0], aim: [0, 0], t: 0, cut: 0, goal: 0, dir: 0, arm: 0, speed: 0, path: [], ends: null, wait: 0, fast: 1, best: Math.max(...cards.map(tier)), shake: 0, flash: 0 }; conf = [];
    $('shop').hidden = true; $('roll').hidden = false; $('roll').className = calm ? '' : 'blade'; document.body.classList.add('rolling'); $('rnext').hidden = true; $('rhint').textContent = calm ? 'Tap the cards' : `${touch ? 'Swipe' : 'Slide'} across the pack to slice it open`; $('rskip').hidden = false;
    faces.forEach((b, i) => { b.hidden = i >= cards.length; b.replaceChildren(); b.className = 'face'; b.setAttribute('aria-label', 'Card ' + (i + 1) + ', face down'); }); size();
  }
  function end() { run = null; conf = []; Sound.sliceEnd(); Sound.roll(0); $('roll').hidden = true; document.body.classList.remove('rolling'); g.clearRect(0, 0, bitsBox.width, bitsBox.height); }
  function flip(i) {
    if (!run || run.up[i] || i >= run.cards.length || run.f < O.ready - 8) return; run.up[i] = 1; const c = run.cards[i], [what, k, st] = c, T = tier(c), t = what < 2 ? C.towers[k] : null, b = faces[i]; Sound.flip(T);
    const top = what === 1 ? `Duplicate, ${TIERS[T].toLowerCase()}` : TIERS[T], name = t ? t.name : `${C.refund} pesos back`, text = what === 0 ? t.desc : what === 1 ? `${'★'.repeat(st)} Gold star ${st} of ${STARS}. ${st * 5}% more damage and ${st * 5}% cheaper.` : 'Every build of this kind already has all its stars.';
    b.style.setProperty('--c', COL[T]); b.replaceChildren(el('em', { textContent: top }), what < 2 ? copy(k) : el('strong', { textContent: '+' + C.refund }), el('b', { textContent: name }), el('small', { textContent: text })); b.setAttribute('aria-label', `${name}, ${top}. ${text}`);
    later(() => { b.classList.add('up', 't' + T); burst(b, T); }, calm ? 0 : 260);
    if (run.up.slice(0, run.cards.length).every(x => x)) { $('rskip').hidden = true; $('rhint').textContent = ''; later(() => { $('rnext').hidden = false; $('ragain').hidden = !able(); $('ragain').textContent = `Open another, ${C.price}`; $('rleft').textContent = `${cash()} pesos left`; }, calm ? 0 : 700); }
  }
  function burst(b, T) {
    if (calm) return; const r = b.getBoundingClientRect(), n = [0, 8, 14, 24, 44, 90, 140, 230][T], cs = ['#ff3d73', '#ffb52e', '#1fa89a', '#f7ead0', COL[T]];
    if (T > 4) { run.flash = T > 6 ? 1 : .5; run.shake = T > 6 ? 1 : .4; run.tint = COL[T]; }
    for (let i = 0; i < n; i++) { const a = Math.random() * 6.28, s = (120 + Math.random() * 420) * (T > 4 ? 1.5 : 1); bit(r.left + r.width / 2, r.top + r.height / 2, Math.cos(a) * s, Math.sin(a) * s - 220, 5 + Math.random() * 8, cs[i % 5], 1.6 + Math.random() * 1.4); }
  }
  const star = (x, y, w) => { if (conf.length < 400) conf.push({ x: x + (Math.random() - .5) * w * .28, y: y + (Math.random() - .5) * w * .28, vx: (Math.random() - .5) * 30, vy: -250 - Math.random() * 30, a: 0, w: w * (.03 + Math.random() ** 2 * .07), c: ['255,255,255', '255,226,150', '255,170,214', '160,240,255'][Math.random() * 4 | 0], t: .5 + Math.random() * .5, m: 1, s: 1 }); };
  const bit = (x, y, vx, vy, w, c, t) => { if (conf.length < 500) conf.push({ x, y, vx, vy, a: Math.random() * 6, w, c, t }); };
  $('rskip').onclick = () => { if (!run) return; if (run.f < O.ready) { run.open = true; run.cut = 1; run.f = O.ready; Sound.sliceEnd(); Sound.crinkle(.5, .8); opened(); } run.cards.forEach((_, i) => later(() => flip(i), i * 260)); };
  $('rdone').onclick = () => { end(); openShop(); }; $('ragain').onclick = () => { end(); buy(); }; $('rdeck').onclick = () => { end(); openDeck(); };

  // The blade is wherever the mouse or the finger is. Coming in from either edge of the pack starts the cut, and it goes as far as the hand has gone.
  function hand(e) {
    const r = run; if (!r) return; const x = e.clientX, y = e.clientY, was = r.hand; r.hand = [x, y]; r.aim = [(x / innerWidth - .5) * 2, (y / innerHeight - .5) * 2];
    if (r.open || !r.ends || r.f < 12) return; r.path.push([x, y, r.t]); if (r.path.length > 40) r.path.shift();
    const [[x0, y0], [x1, y1]] = r.ends, w = x1 - x0, p = (x - x0) / w, line = y0 + (y1 - y0) * Math.max(0, Math.min(1, p)), near = Math.abs(y - line) < w * .8;
    // The cut starts at one end of the foil strip and moves along it. Wandering over the rest of the pack only plays the bells.
    const along = Math.abs(y - line) < w * .3; if (!r.goal) { if (!along) r.arm = 0; else if (p < .08) r.arm = 1; else if (p > .92) r.arm = -1; else if (was && Math.abs(y - was[1]) > Math.abs(x - was[0]) * 1.6 + 6) r.arm = 0; }
    const q = r.arm < 0 ? 1 - p : p;
    if (r.arm && near && q > (r.goal ? .02 : .1)) { if (!r.dir) r.dir = r.arm; r.goal = Math.max(r.goal, Math.min(1, q > .94 ? 1 : q)); }
    // Before the cut, moving over the pack plays it like little glass bells: higher to the right and toward the top.
    else if (!r.goal && was && p > -.35 && p < 1.35 && y > y0 - w * .4 && y < y0 + w * 1.6) {
      r.way = (r.way || 0) + Math.hypot(x - was[0], y - was[1]); if (r.way > w * .085 && r.t - r.wait > .045) { r.way = 0; r.wait = r.t; const h = 1 - (y - y0) / (w * 1.5); Sound.twinkle(Math.max(0, Math.min(1, p * .62 + h * .38)), r.aim[0]); star(x, y, w); star(x, y, w); }
    }
  }
  $('roll').onpointermove = e => { for (const q of e.getCoalescedEvents?.() || []) hand(q); hand(e); };
  $('roll').onpointerdown = e => { if (!run || e.target.closest('button')) return; if (e.pointerType !== 'mouse') { run.path = []; if (!run.goal) run.arm = 0; } hand(e); if (run.open) run.fast = 1.8; };
  const slice = () => { if (!run || run.open) return; if (!run.dir) run.dir = 1; run.goal = 1; run.f = Math.max(run.f, 12); };
  function opened() { $('rhint').textContent = ''; $('roll').className = ''; Sound.roll(2); }
  addEventListener('keydown', e => { if (!run) return; if (e.key === 'Escape') $('rskip').hidden ? $('rdone').click() : $('rskip').click(); else if ((e.key === ' ' || e.key === 'Enter') && !e.target.closest?.('button')) { e.preventDefault(); run.open ? run.up.forEach((u, i) => u || flip(i)) : slice(); } }, true);
  const size = () => { bitsBox.width = innerWidth; bitsBox.height = innerHeight; }; addEventListener('resize', () => run && size());

  const mul = (A, B) => { const o = []; for (let r = 0; r < 3; r++) for (let c = 0; c < 4; c++) o.push(A[r * 4] * B[c] + A[r * 4 + 1] * B[4 + c] + A[r * 4 + 2] * B[8 + c] + (c === 3 ? A[r * 4 + 3] : 0)); return o; };
  const ry = a => { const s = Math.sin(a), c = Math.cos(a); return [c, 0, s, 0, 0, 1, 0, 0, -s, 0, c, 0]; }, rx = a => { const s = Math.sin(a), c = Math.cos(a); return [1, 0, 0, 0, 0, c, -s, 0, 0, s, c, 0]; }, move = (x, y, z) => [1, 0, 0, x, 0, 1, 0, y, 0, 0, 1, z];
  const rz = a => { const s = Math.sin(a), c = Math.cos(a); return [c, -s, 0, 0, s, c, 0, 0, 0, 0, 1, 0]; }, big = k => [k, 0, 0, 0, 0, k, 0, 0, 0, 0, k, 0], mix = (a, b, u, o = 0) => { const m = []; for (let q = o; q < o + 12; q++) m.push(a[q] + (b[q] - a[q]) * u); return m; };
  // The other way round, for a cut from right to left. Slices turn about their other edge there.
  const flipX = (M, w) => { const m = [M[0], -M[1], -M[2], -M[3], -M[4], M[5], M[6], M[7], -M[8], M[9], M[10], M[11]]; for (const r of [0, 4, 8]) m[r + 3] += m[r] * w; return m; };
  const ease = x => x < .5 ? 4 * x * x * x : 1 - (2 - 2 * x) ** 3 / 2, soft = (a, b, x) => { x = Math.max(0, Math.min(1, (x - a) / (b - a))); return x * x * (3 - 2 * x); };
  const cues = [[12, () => Sound.thud()], [66, () => Sound.slide()], [96, () => Sound.spin()], [115, () => Sound.deal(0)], [120, () => Sound.deal(1)], [125, () => Sound.deal(2)], [O.ready, () => { $('rhint').textContent = 'Tap the cards'; }]];
  const NAMES = ['PackBody', 'Card0', 'Card1', 'Card2'], enc = new TextEncoder();
  function frame(dt) {
    const P = O, r = run, was = r.f, N = P.n, last = P.frames - 1; r.t += dt;
    if (r.f < 30 || r.open && r.f < last) r.f = Math.min(r.f + dt * P.fps * (r.open ? r.fast : 1), r.open ? last : 30);
    if (!r.open) { // the cut follows the hand, a little behind it
      const c = r.cut; r.cut = Math.min(r.goal, r.cut + Math.min((r.goal - r.cut) * Math.min(1, dt * 26) + dt * .3, dt * 5)); const sp = dt > 0 ? (r.cut - c) / dt : 0; r.speed += (sp - r.speed) * Math.min(1, dt * 24);
      const where = r.dir < 0 ? 1 - r.cut : r.cut; if (r.goal) { Sound.slice(r.speed, where); r.snap = (r.snap || 0) + r.cut - c; if (r.snap > .07) { r.snap = 0; Sound.crinkle(.2, .75 + Math.min(.5, r.speed * .3), where - .5); } }
      if (r.ends && r.cut > c) { const [a, b] = r.ends, x = a[0] + (b[0] - a[0]) * where, y = a[1] + (b[1] - a[1]) * where; for (let n = (r.cut - c) * 110; n > Math.random(); n--) bit(x, y, -r.dir * (60 + Math.random() * 260), -40 - Math.random() * 300, 2 + Math.random() * 5, Math.random() < .55 ? '#ffcf5e' : Math.random() < .5 ? '#fff4d0' : '#ff4f7a', .5 + Math.random() * .8); }
      if (r.cut > .995) { r.open = true; r.f = P.tear; r.cut = 1; r.shake = .7; r.flash = .35; r.tint = COL[r.best]; Sound.rip(); opened(); if (r.ends) for (let i = 0; i < 46; i++) { const u = Math.random(), [a, b] = r.ends; bit(a[0] + (b[0] - a[0]) * u, a[1], (u - .5) * 500 + (Math.random() - .5) * 200, -180 - Math.random() * 420, 3 + Math.random() * 6, ['#ffcf5e', '#fff4d0', COL[r.best]][i % 3], .8 + Math.random()); } }
    }
    for (const [f, fn] of cues) if (was < f && r.f >= f) fn();
    for (const k of [0, 1]) r.tilt[k] += (r.aim[k] - r.tilt[k]) * Math.min(1, dt * 7); r.shake = Math.max(0, r.shake - dt * 2.2); r.flash = Math.max(0, r.flash - dt * 1.6);
    const i = Math.min(last - 1, r.f | 0), u = r.f - i, out = [], idle = r.open ? 1 - soft(P.tear, P.tear + 14, r.f) : Math.min(1, r.f / 30), tall = innerWidth / innerHeight < .8, zoom = 1 + (tall ? .55 : .24) * (1 - soft(P.tear + 10, P.tear + 50, r.f)) * (r.open && calm ? 0 : 1), jig = calm ? 0 : r.shake * .035 + (r.open ? 0 : Math.min(1, r.speed / 2) * .012), j1 = Math.sin(r.t * 61) * jig, j2 = Math.sin(r.t * 47 + 1) * jig;
    const pull = r.open ? 0 : r.cut * r.dir * .05 * Math.min(1, r.speed), sway = mul(mul(mul(move(j1, j2 + (tall ? -.07 : .30) * (zoom - 1), 0), big(zoom)), mul(ry((r.tilt[0] * .28 + Math.sin(r.t * 1.3) * .05) * idle), rx((r.tilt[1] * .16 + Math.sin(r.t * 1.7) * .03) * idle))), rz(j2 * 1.6 - pull));
    const put = (M, tint, hide) => { for (let q = 0; q < 12; q++) out.push(M[q]); out.push(tint[0], tint[1], tint[2], hide ? -9 : 6); }, W1 = [1, 1, 1]; let pack;
    NAMES.forEach((n, j) => {
      let M = mix(P.tracks[n][i], P.tracks[n][i + 1], u), tint = W1; const hide = j > 0 && (j > r.cards.length); if (!calm) M = mul(sway, M);
      if (j && !hide) {
        const c = j - 1; r.turn[c] = Math.min(r.up[c], r.turn[c] + dt * (calm ? 99 : 2.6) * r.up[c]); const e = ease(r.turn[c]); if (e > .5) tint = lin(COL[tier(r.cards[c])]);
        // Tall windows get two cards over one, so they stay big enough to read.
        if (tall) { const w = soft(P.tear + 55, P.ready - 2, r.f); M = mul(move(([-.5, .5, 0][c] - (c - 1) * 1.02) * w, [.66, .66, -.6][c] * w, 0), M); }
        const lift = Math.sin(e * Math.PI) * .35, bob = r.f >= P.ready ? Math.sin(r.t * 1.6 + c) * .012 : 0; M = mul(mul(move(0, bob, lift), M), ry(e * Math.PI + (r.up[c] || r.f < P.ready ? 0 : r.tilt[0] * .12)));
      }
      if (!j) pack = M; put(M, tint, hide || !j && r.f > 110 || j > 0 && r.f < 63);
    });
    // The strip: poses for the cut while the hand is on it, the flight once it is off.
    const L = r.open ? P.fly : P.cut, at0 = r.open ? Math.max(0, r.f - P.tear) : r.cut * (L.length - 1), a = Math.min(L.length - 2, at0 | 0), v0 = Math.min(1, at0 - a), gone = r.open && r.f > 95;
    for (let k = 0; k < N; k++) { const M = r.dir < 0 ? flipX(mix(L[a], L[a + 1], v0, (N - 1 - k) * 12), 1 / N) : mix(L[a], L[a + 1], v0, k * 12); put(mul(pack, M), W1, gone); }
    say(out.map(x => x.toFixed(4)).join(','));
    W.cards_view(NAMES.length + N, innerWidth / innerHeight, r.t); Render.studio(0, 0, canvas.width, canvas.height, [.115, .035, .055]);
    // Lay the printed fronts exactly over the models.
    const v = new Float32Array(W.memory.buffer, W.buf_ptr(5), 16), at = (x, y, z) => { const w = v[3] * x + v[7] * y + v[11] * z + v[15]; return [((v[0] * x + v[4] * y + v[8] * z + v[12]) / w * .5 + .5) * innerWidth, (.5 - (v[1] * x + v[5] * y + v[9] * z + v[13]) / w * .5) * innerHeight]; }, on = (M, x, y, z) => at(M[0] * x + M[1] * y + M[2] * z + M[3], M[4] * x + M[5] * y + M[6] * z + M[7], M[8] * x + M[9] * y + M[10] * z + M[11]);
    r.ends = r.f < 100 ? [on(pack, -.5, .56, .05), on(pack, .5, .56, .05)] : null;
    if (r.f >= P.ready - 1) faces.forEach((b, c) => { if (c >= r.cards.length) return; const m = out.slice((c + 1) * 16, (c + 1) * 16 + 12), z = m[11] + .02, [x0, y0] = at(m[3] - .42, m[7] + .60, z), [x1, y1] = at(m[3] + .42, m[7] - .60, z); b.style.transform = `translate(${x0}px,${y0}px)`; b.style.width = x1 - x0 + 'px'; b.style.height = y1 - y0 + 'px'; b.style.fontSize = (x1 - x0) / 11.5 + 'px'; b.classList.add('on'); });
    paint(r, dt);
  }
  // Everything drawn flat on top: the line to follow, the light in the cut, the blade's trail and the scraps of foil.
  function paint(r, dt) {
    const busy = conf.length || r.flash > 0 || r.path.length || !r.open || r.f < 100; if (!busy && !r.had) return; r.had = busy; const w = bitsBox.width, h = bitsBox.height; g.clearRect(0, 0, w, h); if (calm) return;
    if (r.ends && r.f > 24) {
      const [[x0, y0], [x1, y1]] = r.ends, X = u => x0 + (x1 - x0) * u, Y = u => y0 + (y1 - y0) * u, len = x1 - x0, from = r.dir < 0 ? 1 : 0, to = r.dir < 0 ? 1 - r.cut : r.cut, fade = r.open ? Math.max(0, 1 - (r.f - O.tear) / 34) : 1;
      if (!r.open) { // where to cut
        const a = Math.min(1, (r.f - 24) / 6); g.setLineDash([len * .022, len * .02]); g.lineWidth = Math.max(2, len * .006); g.strokeStyle = `rgba(255,244,208,${.8 * a})`; g.beginPath(); g.moveTo(X(r.dir < 0 ? 0 : r.cut), Y(r.dir < 0 ? 0 : r.cut)); g.lineTo(X(r.dir < 0 ? to : 1), Y(r.dir < 0 ? to : 1)); g.stroke(); g.setLineDash([]);
        if (!r.goal) { const s = (r.t * .62) % 1.5, u = -.12 + Math.min(1, s) * 1.24, k = Math.sin(Math.min(1, s) * Math.PI) * a; g.globalCompositeOperation = 'lighter'; const q = g.createLinearGradient(X(u - .34), 0, X(u), 0); q.addColorStop(0, 'rgba(255,181,46,0)'); q.addColorStop(1, `rgba(255,240,200,${.9 * k})`); g.strokeStyle = q; g.lineWidth = len * .016; g.lineCap = 'round'; g.beginPath(); g.moveTo(X(u - .34), Y(u - .34)); g.lineTo(X(u), Y(u)); g.stroke(); spot(X(u), Y(u), len * .07, '255,225,150', k); g.globalCompositeOperation = 'source-over'; }
      }
      if (r.cut > 0) { // light gets out through the opening
        g.globalCompositeOperation = 'lighter'; const c = r.open ? lin(COL[r.best]).map(x => x ** .4545 * 255 | 0).join() : '255,190,90', n = 16, up = len * (r.open ? .75 : .30) * (.6 + .4 * fade);
        for (let i = 0; i < n; i++) { const u = from + (to - from) * (i + .5) / n, wob = .55 + .45 * Math.sin(r.t * 5 + i * 2.4), x = X(u), y = Y(u), lean = (u - .5) * len * .5, q = g.createLinearGradient(x, y, x + lean * .6, y - up * wob); q.addColorStop(0, `rgba(${c},${.34 * fade})`); q.addColorStop(1, `rgba(${c},0)`); g.fillStyle = q; const b = len * r.cut / n * .7; g.beginPath(); g.moveTo(x - b, y); g.lineTo(x + b, y); g.lineTo(x + lean + b * 2.6, y - up * wob); g.lineTo(x + lean - b * 2.6, y - up * wob); g.fill(); }
        g.strokeStyle = `rgba(255,250,225,${.95 * fade})`; g.lineWidth = Math.max(2, len * .011); g.lineCap = 'round'; g.beginPath(); g.moveTo(X(from), Y(from)); g.lineTo(X(to), Y(to)); g.stroke(); g.strokeStyle = `rgba(${c},${.35 * fade})`; g.lineWidth = len * .035; g.stroke();
        if (!r.open) spot(X(to), Y(to), len * (.07 + Math.min(1, r.speed) * .10), '255,235,170', 1); g.globalCompositeOperation = 'source-over';
      }
    }
    // The blade's trail, thick by the hand and gone behind it.
    r.path = r.path.filter(p => r.t - p[2] < .2); const p = r.path;
    if (p.length > 2 && !r.open) { g.globalCompositeOperation = 'lighter'; g.lineCap = g.lineJoin = 'round'; for (const [k, c] of [[15, '255,120,60'], [6, '255,248,225']]) for (let i = 1; i < p.length; i++) { const q = (1 - (r.t - p[i][2]) / .2) * i / p.length; g.strokeStyle = `rgba(${c},${q * (k > 9 ? .3 : .9)})`; g.lineWidth = Math.max(.5, k * q); g.beginPath(); g.moveTo(p[i - 1][0], p[i - 1][1]); g.lineTo(p[i][0], p[i][1]); g.stroke(); } g.globalCompositeOperation = 'source-over'; }
    for (const q of conf) { q.t -= dt; q.vy += 620 * dt; q.vx *= 1 - Math.min(.9, dt * 1.2); q.vy *= 1 - Math.min(.9, dt * 1.4); q.x += q.vx * dt; q.y += q.vy * dt; q.a += dt * 6; if (q.t <= 0) continue; if (q.s) { q.vy = -14; twinkle(q); continue; } const k = Math.abs(Math.cos(q.a * 1.7)); g.globalAlpha = Math.min(1, q.t * 2); g.fillStyle = q.c; g.save(); g.translate(q.x, q.y); g.rotate(q.a); g.fillRect(-q.w / 2, -q.w * .3 * k, q.w, q.w * .6 * k + 1); g.restore(); } g.globalAlpha = 1; conf = conf.filter(q => q.t > 0);
    if (r.flash > 0) { g.globalAlpha = r.flash * .5; g.fillStyle = r.tint || '#fff'; g.fillRect(0, 0, w, h); g.globalAlpha = 1; }
  }
  // A four-pointed glint that opens and closes.
  function twinkle(q) { const k = Math.sin(Math.min(1, q.t / .9) * Math.PI), s = q.w * k * 1.5; if (s < .5) return; g.globalAlpha = 1; g.globalCompositeOperation = 'lighter'; spot(q.x, q.y, s * .75, q.c, .55 * k); g.fillStyle = `rgba(255,255,255,${k})`; g.beginPath(); for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4, d = i % 2 ? s * .13 : i % 4 ? s * .7 : s; g.lineTo(q.x + Math.sin(a) * d, q.y - Math.cos(a) * d); } g.fill(); g.globalCompositeOperation = 'source-over'; }
  function spot(x, y, s, c, k) { const q = g.createRadialGradient(x, y, 0, x, y, s); q.addColorStop(0, `rgba(255,255,255,${.95 * k})`); q.addColorStop(.25, `rgba(${c},${.6 * k})`); q.addColorStop(1, `rgba(${c},0)`); g.fillStyle = q; g.fillRect(x - s, y - s, s * 2, s * 2); }
  return { get busy() { return !!run; }, frame, openDeck, openShop, get deck() { return deck; }, get pesos() { return pesos; }, get cash() { return cash(); }, earn(n) { pesos += n; keep(); }, own, price, stars, tell, get secrets() { return all.filter(k => kind(k) === SECRET && own.has(k)).length; }, get shine() { return all.reduce((n, k) => n + real(k), 0); }, bend, TIERS, COL, MAX, get ready() { return able(); }, begin, end, flip, slice, buy, get run() { return run; } };
};
