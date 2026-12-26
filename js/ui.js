// The page around the Rust module: menus, buttons, input, and showing what the game reports.
'use strict';
(async () => {
  const $ = id => document.getElementById(id), root = document.body, canvas = $('view');
  const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
  const store = { get(k, d) { try { return JSON.parse(localStorage.getItem('plomo.' + k)) ?? d; } catch { return d; } }, set(k, v) { if (window.Fresh?.done) return; try { localStorage.setItem('plomo.' + k, JSON.stringify(v)); } catch {} } };
  const fail = t => { $('load').hidden = false; $('load').className = 'failed'; $('load').firstChild.textContent = t; }, progress = p => $('load').style.setProperty('--p', p);
  // The game's functions live in W for good. If the Rust side ever stops with an error, a fresh copy of the module moves in behind the same names.
  const W = {}; let mod, down = false, rescue = () => {};
  const wake = async () => {
    const x = (await WebAssembly.instantiate(mod, {})).exports; W.memory = x.memory;
    for (const k in x) if (typeof x[k] === 'function') W[k] = (...a) => { if (down) return 0; try { return x[k](...a); } catch (e) { down = true; console.error(k, e); setTimeout(() => rescue(e), 0); return 0; } };
    down = false; W.init(); W.calm(calm ? 1 : 0);
  };
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  try {
    const raw = atob(PLOMO_WASM), b = new Uint8Array(raw.length); for (let i = 0; i < b.length; i++) b[i] = raw.charCodeAt(i);
    mod = await WebAssembly.compile(b); await wake();
  } catch (e) { console.error(e); return fail('This browser could not start the game.'); }
  const dec = new TextDecoder(), enc = new TextEncoder(), json = n => JSON.parse(dec.decode(new Uint8Array(W.memory.buffer, W.text_ptr(), n)));
  const say = t => { const b = enc.encode(t), p = W.input(b.length); if (!down) new Uint8Array(W.memory.buffer, p, b.length).set(b); };
  // Ultra low has its own light models, pictures and shaders, so it is chosen before anything big is loaded.
  // Automatic picks it for machines that say they are weak, and for those that could not keep up last time.
  const gpu = () => { try { const g = document.createElement('canvas').getContext('webgl2'), i = g.getExtension('WEBGL_debug_renderer_info'), n = g.getParameter(i ? i.UNMASKED_RENDERER_WEBGL : g.RENDERER); g.getExtension('WEBGL_lose_context')?.loseContext(); return n; } catch { return ''; } };
  const mem = navigator.deviceMemory || 8, frail = () => mem <= 2 || mem <= 4 && (navigator.hardwareConcurrency || 8) <= 2 || /swiftshader|llvmpipe|softpipe|basic render/i.test(gpu());
  if (/[#&]ultra/.test(location.hash)) { store.set('gfx', 'ultra'); history.replaceState(null, '', location.pathname + location.search); }
  let gfx = store.get('gfx', 'auto'), light = gfx === 'ultra' || gfx === 'auto' && (store.get('weak', false) || frail());
  $('easy').hidden = light; $('easy').onclick = () => { store.set('gfx', 'ultra'); location.replace(location.pathname + location.search); };
  let ok = false; try { ok = Render.init(canvas, W, light); } catch (e) { console.error(e); }
  if (!ok) return fail('Plomo needs WebGL 2, and this browser does not offer it.');
  const C = json(W.catalog()), seed = () => Math.random() * 1e6 | 0, touch = matchMedia('(pointer: coarse)').matches;
  const money = n => '$' + Math.round(n).toLocaleString('en-US');

  // Phones get smaller textures and no second look at the memory budget.
  const small = (navigator.deviceMemory || 8) <= 4 || Math.min(screen.width, screen.height) < 500 && touch;
  progress(.12); try { await Render.core(C.models, small); } catch (e) { console.error(e); return fail('The models did not arrive. Check the connection and reload the page.'); } progress(.7);

  // ---- pictures rendered once from the game's own models ----
  const SHOP = 160;
  canvas.width = canvas.height = SHOP;
  const shots = C.towers.map((_, k) => { W.thumb(k); Render.studio(0, 0, SHOP, SHOP, [.259, .102, .125]); const c = el('canvas', { width: SHOP, height: SHOP }); const x = c.getContext('2d'); x.drawImage(canvas, 0, 0);
    const im = x.getImageData(0, 0, SHOP, SHOP), d = im.data; for (let i = 0; i < d.length; i += 4) if (Math.abs(d[i] - 66) + Math.abs(d[i + 1] - 26) + Math.abs(d[i + 2] - 32) < 7) d[i + 3] = 0; x.putImageData(im, 0, 0); return c; });
  W.skeeter(1.2, .35, 1); Render.studio(0, 0, SHOP, SHOP, [.86, .34, .2]); $('sface').getContext('2d').drawImage(canvas, 0, 0, 180, 180); progress(.8);
  let pickMap = store.get('map', 0), pickDiff = store.get('diff', 1), best = store.get('best', {}); if (!C.maps[pickMap]) pickMap = 0;
  C.maps.forEach((m, i) => { const b = el('button', { onclick() { pickMap = i; store.set('map', i); menuState(); } }, el('img', { src: `maps/${i}.webp`, alt: '', loading: 'lazy' }), el('b', { textContent: m.name }), el('span', { textContent: m.desc }), el('small')); $('maps').append(b); });
  const Cd = makeCards({ W, C, $, el, store, json, say, shots, canvas, calm, changed: () => Cd2 && crew() }); let Cd2 = Cd;
  const Tr = makeTrophies({ $, el, store, Cd, Sound, feed: (k, t) => feed(k, t) }); $('totrophies').onclick = () => Tr.open();
  const Ch = makeCheats({ W, C, $, el, calm, Cd, live: () => playing && !over && tutStep < 0, act: () => { hudT = 0; if (S && playing) deal(hand); } });
  function crew() { $('mini').replaceChildren(...Cd.deck.map(k => { const c = el('canvas', { width: 80, height: 80, title: C.towers[k].name }); c.getContext('2d').drawImage(shots[k], 0, 0, 80, 80); c.style.setProperty('--c', Cd.COL[C.towers[k].tier]); return c; })); $('tpesos').textContent = Cd.cash + ' pesos'; $('toshop').classList.toggle('ready', Cd.ready); }
  $('todeck').onclick = Cd.openDeck; $('toshop').onclick = () => { Sound.start(); Cd.openShop(); };
  C.diffs.forEach((d, i) => { const b = el('button', { textContent: d, onclick() { pickDiff = i; store.set('diff', i); menuState(); } }); b.setAttribute('role', 'radio'); $('diffs').append(b); });
  function menuState() {
    [...$('maps').children].forEach((b, i) => { b.setAttribute('aria-pressed', i === pickMap); b.lastChild.textContent = best[i] ? 'Best: wave ' + best[i] : ''; });
    [...$('diffs').children].forEach((b, i) => b.setAttribute('aria-checked', i === pickDiff));
    crew(); const s = store.get('run'); $('cont').hidden = !s; if (s) $('cont').textContent = `Continue ${C.maps[s.map].name}, wave ${s.wave + 1}`;
  }
  // Cut-paper bunting across the title.
  { const cols = ['#ff3d73', '#ffb52e', '#1fa89a', '#f21038a', '#e8303a', '#f7ead0'], n = 18; let h = '<defs><mask id="pm" maskContentUnits="objectBoundingBox"><rect width="1" height="1" fill="#fff"/><g fill="#000"><circle cx=".5" cy=".42" r=".17"/><circle cx=".18" cy=".2" r=".07"/><circle cx=".82" cy=".2" r=".07"/><circle cx=".2" cy=".72" r=".08"/><circle cx=".8" cy=".72" r=".08"/><rect x=".42" y=".68" width=".05" height=".13"/><rect x=".53" y=".68" width=".05" height=".13"/></g><circle cx=".44" cy=".41" r=".045" fill="#fff"/><circle cx=".56" cy=".41" r=".045" fill="#fff"/></mask></defs>';
    for (let i = 0; i < n; i++) { const x = i * 112, y = 8 + Math.sin(((i % 6) + .5) / 6 * Math.PI) * 20; h += `<path mask="url(#pm)" fill="${cols[i % 6]}" d="M${x + 5} ${y}h102v62l-8.500 9-8.500-9-8.500 9-8.500-9-8.500 9-8.500-9-8.500 9-8.500-9-8.500 9-8.500-9-8.500 9-8.500-9z"/>`; }
    $('papel').innerHTML = h + `<path d="${Array.from({ length: 3 }, (_, i) => `M${i * 672} 8q336 42 672 0`).join('')}" fill="none" stroke="#f7ead0" stroke-width="2"/>`; }

  // ---- state ----
  let S = null, playing = false, paused = false, speed = 1, last = 0, hudT = 0, build = -1, keys = {}, bark = null, tutStep = -1, seen = {}, time = 0, savedWave = -1, over = false, tier = 2, res = 0, held = 0, due = false, slow = 0, tierT = 0, ptr = { x: 0, y: 0 };
  Object.assign(Sound.vols, store.get('vols', {}));

  // ---- interface that is built once ----
  const PIC = [
    '<path d="M2 14l9-3 5-8 2 .600-1.500 7.400 5 1.500v2l-5.500 0-6 5-2-.500 2-4.500-6 1.500z"/><path d="M8 19h2v3H8zM12 18h2v3h-2z"/>',
    '<path d="M3 5l9-2 1.500 5.500-9 2.200z"/><path d="M11 10l10 1.500-.900 5.600-10-1.500z"/><path d="M3 15l8.500 2.800-1.700 4.700L1.500 19.500z"/>',
    '<path d="M13 1L4 14h6l-2 9 11-14h-7z"/>',
    '<path d="M3 7h18v12H3z"/><path fill="#2a0f14" d="M3 7l9 7 9-7v2l-9 7-9-7z"/>',
    '<path d="M2 11c4 2 16 2 20 0-1 3-19 3-20 0zM7 10c0-7 10-7 10 0-3 1-7 1-10 0z"/><path d="M8 14h8v3a4 5 0 0 1-8 0z"/>'];
  const pw = [...C.powers.map((p, i) => [p.name, p.desc, 'ZXCV'[i]]), ['El Jefe', 'Send him somewhere. Builds near him shoot faster.', 'J']].map(([n, d, k], i) => {
    const b = el('button', { innerHTML: `<i></i><svg viewBox="0 0 24 24">${PIC[i]}</svg><em></em>` }); b.setAttribute('aria-label', n);
    b.onclick = () => usePower(i); tip(b, n, `${d} (${k})`); $('powers').append(b); return b;
  });
  const cards = C.towers.map((t, k) => {
    const b = el('button', {}, shots[k], el('span', { textContent: t.name }), el('b'));
    tip(b, t.name, t.desc);
    b.onclick = () => { if (b.skip) { b.skip = false; return; } choose(build === k ? -1 : k); };
    // Dragging a card up onto the field carries the build with it.
    b.onpointerdown = e => { b.from = [e.clientX, e.clientY]; };
    b.onpointermove = e => {
      if (!b.from) return;
      if (!b.drag && b.from[1] - e.clientY > 26) { b.drag = true; b.skip = true; b.setPointerCapture(e.pointerId); choose(k, e.clientX, e.clientY); }
      if (b.drag) hover(e.clientX, e.clientY - (e.pointerType === 'touch' ? 60 : 0));
    };
    b.onpointerup = b.onpointercancel = e => {
      b.from = null; if (!b.drag) return; b.drag = false; setTimeout(() => b.skip = false, 50);
      if (e.clientY > $('bar').getBoundingClientRect().top || e.type === 'pointercancel') choose(-1); else if (W.place(0)) choose(-1);
    };
    return b;
  });
  function tip(b, h, t) {
    b.addEventListener('pointerenter', e => { if (e.pointerType !== 'mouse') return; const q = $('tip'), r = b.getBoundingClientRect(); q.replaceChildren(el('b', { textContent: h }), t); q.hidden = false; const side = r.left < 100 && r.bottom < innerHeight - 110; q.style.left = (side ? r.right + 10 : Math.max(8, Math.min(innerWidth - 258, r.left + r.width / 2 - 125))) + 'px'; q.style.bottom = side ? innerHeight - r.bottom + 'px' : ''; });
    b.addEventListener('pointerleave', () => { $('tip').hidden = true; });
  }
  for (let i = 0; i < 5; i++) $('stars').append(el('i'));
  $('keys').textContent = touch ? 'Drag to move the camera, pinch to zoom, twist to turn. Tap a build, drag it into place, then press Build here. You can also drag a card straight onto the field.' : 'Drag or WASD to move, scroll to zoom, Q and E to turn. 1 to 0 pick your first ten builds, Shift with 1 to 0 the next ten. Hold Shift to place several. Z X C V for powers. Right-click sends El Jefe. U upgrades, Delete sells. Space sends the wave, F changes speed, P pauses.';

  function choose(k, x, y) {
    if (k >= 0 && S && S.tut >= 0 && S.tut < 3) k = -1;
    build = k; if (x == null) { x = touch ? innerWidth / 2 : ptr.x; y = touch ? innerHeight * .42 : ptr.y; }
    if (k < 0) W.cancel(); else W.set_build(k, x, y);
    root.classList.toggle('placing', k >= 0); hudT = 0; $('tip').hidden = true;
  }
  function hover(x, y) { ptr = { x, y }; W.hover(x, y); }
  function usePower(i) { build = -1; if (i === 4) W.patron_mode(); else { const r = W.power(i, touch ? innerWidth / 2 : ptr.x, touch ? innerHeight * .4 : ptr.y); if (r === 1) flash(pw[i]); } hudT = 0; }
  function flash(b) { b.animate && !calm && b.animate([{ background: '#ffb52e' }, {}], 500); }
  function place(more) { const r = W.place(more ? 1 : 0); hudT = 0; if (r && !more) { build = -1; } return r; }
  $('ok').onclick = () => { if (S.aim >= 0) { W.click(ptr.x, ptr.y); } else place(false); hudT = 0; };
  $('no').onclick = () => choose(-1);
  $('ship').onclick = e => { const n = e.target.dataset.n; if (n) { W.ship(n === 'half' ? Math.max(1, S.stash >> 1) : +n); hudT = 0; } };
  $('send').onclick = () => { W.start_wave(); hudT = 0; };
  $('speed').onclick = () => { const l = Ch.on('hyper') ? [1, 2, 3, 5, 8] : [1, 2, 3]; speed = l[(l.indexOf(speed) + 1) % l.length]; $('speed').textContent = speed + 'x'; };
  $('pause').onclick = () => pause(true); $('resume').onclick = () => pause(false);
  // Hides everything but the field for a clean picture. The camera still moves.
  $('photo').onclick = () => {
    $('menu').hidden = true; root.classList.add('photo'); photo = true;
    const b = el('button', { id: 'shutter', textContent: 'Done' }); root.append(b);
    b.onclick = () => { b.remove(); root.classList.remove('photo'); photo = false; $('menu').hidden = false; $('photo').focus({ preventScroll: true }); };
  };
  function pause(p) { if (!playing || over) return; paused = p; $('menu').hidden = !p; keys = {}; if (p) { $('resume').focus({ preventScroll: true }); Sound.hush(); } }
  for (const k of ['sfx', 'mus', 'voice']) { $('v-' + k).value = Sound.vols[k]; $('v-' + k).oninput = e => { Sound.vols[k] = +e.target.value; Sound.apply(); store.set('vols', Sound.vols); }; }
  // Two places to choose the graphics: the main menu and the pause menu.
  const pick = [$('gfx'), $('gfx2')]; for (const x of pick) { x.value = gfx; x.onchange = () => { gfx = x.value; for (const y of pick) y.value = gfx; store.set('gfx', gfx); store.set('weak', false); setTier(gfx === 'ultra' || gfx === 'auto' && frail() ? -1 : gfx === 'auto' ? 2 : +gfx); }; }
  // -1 is Ultra low. Going there or back swaps every model and shader, which happens at the next quiet moment.
  function setTier(t) { tier = t; slow = 0; tierT = 0; res = 0; light = t < 0; due = light !== Render.lite; root.classList.toggle('ultra', light); if (!light) Render.set(t > 0 ? 1 : 0, [.6, .8, 1][t], [0, 2, 4][t]); size(); }
  function swap() { due = false; const x = Render.gl.getExtension('WEBGL_lose_context'); if (!x) { save(); location.reload(); return; } swapping = x; x.loseContext(); }

  // ---- starting and stopping ----
  let photo = false, hand = [], loading = false, at = 0; const lessons = C.towers.map((_, k) => k).filter(k => C.towers[k].tier === 0);
  function deal(l) { hand = l.sort((a, b) => C.towers[a].cost - C.towers[b].cost); $('bar').classList.toggle('many', l.length > 14); $('bar').replaceChildren(...l.map(k => { cards[k].lastChild.textContent = '$' + cost(k); return cards[k]; })); $('bar').scrollLeft = 0; }
  // Lessons use the plain prices; everywhere else gold stars count.
  const cost = k => S && S.tut >= 0 ? C.towers[k].cost : Cd.price(k);
  $('bar').addEventListener('wheel', e => { if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) $('bar').scrollLeft += e.deltaY; }, { passive: true });
  // Fetches a map's models the first time it is played.
  async function visit(id) { if (loading) return false; loading = true; const t = setTimeout(() => { $('load').firstChild.textContent = 'On the road to ' + C.maps[id].name; progress(.5); $('load').hidden = false; }, 180); at = id; try { return await Render.map(id, C.maps[id].ground, small); } catch (e) { console.error(e); feed(3, 'That map did not load. Check the connection.'); return false; } finally { clearTimeout(t); $('load').hidden = true; loading = false; } }
  async function begin(id, fn, tut) {
    Sound.start(); if (!await visit(id)) return; S = null; deal(tut ? lessons.slice() : Cd.deck.slice()); fn(); if (tut) W.set_cheats(0); else { Ch.apply(); Cd.tell(true); W.set_stars(); } if (down) return; Render.setMap(); W.frame(0, 0, innerWidth, innerHeight);
    playing = true; paused = over = false; build = -1; seen = {}; bark = null; tutStep = -1; savedWave = -1; earned = 0; speed = 1; $('speed').textContent = '1x';
    $('title').hidden = true; $('menu').hidden = $('end').hidden = true; $('hud').hidden = false; $('feed').replaceChildren(); $('pops').replaceChildren(); $('skeeter').hidden = true; root.classList.remove('menu', 'lesson'); hudT = 0; S = null; fit(); hud(); Tr.start(S); events(true);
  }
  $('play').onclick = () => begin(pickMap, () => W.new_game(pickMap, pickDiff, 0, seed()));
  $('learn').onclick = () => begin(0, () => W.new_game(0, 0, 1, seed()), true);
  // The saved run is read after the map has arrived, so nothing in between can touch it.
  async function resume() {
    const s = store.get('run'); if (!s || !C.maps[s.map] || typeof s.data !== 'string') { store.set('run', null); menuState(); return false; }
    let good = 1; await begin(s.map, () => { say(s.data); good = W.load(seed()); if (!good) W.new_game(s.map, 1, 0, seed()); }); if (!good) store.set('run', null); return playing;
  }
  $('cont').onclick = resume;
  async function home(first) {
    save(); const id = first === true && !store.get('best') ? 0 : pickMap; playing = false; $('hud').hidden = $('menu').hidden = $('end').hidden = $('skeeter').hidden = true; if (!await visit(id)) return; paused = over = false; Sound.hush(); Sound.mood(0); W.new_game(id, 1, 2, seed() % 50); Render.setMap();
    $('hud').hidden = $('menu').hidden = $('end').hidden = $('skeeter').hidden = true; $('title').hidden = false; root.classList.add('menu'); $('pops').replaceChildren(); W.cam_shift(0); menuState();
  }
  $('quit').onclick = $('home').onclick = () => home();
  function save() { if (down || !playing || !S || S.phase !== 0 || S.tut >= 0 || over || S.wave === 0) return; const n = W.save(); store.set('run', { data: dec.decode(new Uint8Array(W.memory.buffer, W.text_ptr(), n)), map: S.map, wave: S.wave }); }
  function finish(won) {
    over = true; if (tutStep < 0 && !Ch.dirty) Tr.look(S, won); store.set('run', null); if (!Ch.dirty) best[S.map] = Math.max(best[S.map] || 0, S.wave); store.set('best', best);
    setTimeout(() => {
      if (!playing) return; choose(-1);
      $('ehead').textContent = won ? 'The plaza is yours' : 'They took it all'; $('etext').textContent = won ? 'Even The General went home. Nobody touches this mercancía.' : `The stash ran dry on wave ${S.wave}.`;
      $('estats').replaceChildren(...[['Wave', S.wave], ['Kills', S.kills], ['Money made', money(S.earned)], ['Bricks shipped', S.shipped], ['Pesos for card packs', earned]].map(([a, b]) => el('div', {}, el('dt', { textContent: a }), el('dd', { textContent: b }))));
      $('again').textContent = won ? 'Keep going, endless' : 'Try again'; $('again').onclick = won ? () => { W.endless(); over = false; $('end').hidden = true; } : () => { const m = S.map, d = S.diff; begin(m, () => W.new_game(m, d, 0, seed())); };
      $('end').hidden = false;
    }, won ? 2500 : 1800);
  }

  // ---- things that happened ----
  function events(quiet) {
    const n = W.events(), a = new Float32Array(W.memory.buffer, W.events_ptr(), n).slice(); W.events_done();
    for (let i = 0; i < n; i += 4) {
      const k = a[i], x = a[i + 1], y = a[i + 2], v = a[i + 3];
      if (k === 0) continue;
      if (quiet && k !== 27) continue;
      if (!playing) continue;
      if (k === 27) { v >= 100 ? sayBark(v - 100) : lesson(v); continue; }
      if (k === 25) { pop(x, y, v); continue; }
      if (k === 43) { if (S && S.tut >= 0) continue; earned += v; Cd.earn(v); setTimeout(() => feed(0, `+${v} pesos for card packs`), 700); }
      if (k === 48) feed(0, 'Streak of ' + v + '! $' + Math.round(Math.min(120, v * 1.5)) + ' extra');
      const pan = (x / innerWidth * 2 - 1) * .7, off = Math.max(0, Math.abs(x / innerWidth * 2 - 1) - 1, Math.abs(y / innerHeight * 2 - 1) - 1);
      Sound.play(k, pan, k <= 2 ? 1 / (1 + off * 3) : v);
      if (k === 26) setTimeout(() => { if (!playing) return; hud(); save(); if (S.tut < 0 && !over && !Ch.dirty) Tr.look(S); }, 100);
    }
  }
  function pop(x, y, v) {
    const box = $('pops'); if (box.childElementCount > 24 || x < 0 || y < 0 || x > innerWidth || y > innerHeight) return;
    const b = el('b', { textContent: '+$' + Math.round(v) }); if (v >= 100) b.style.fontSize = '30px'; box.append(b);
    b.animate([{ transform: `translate(${x - 18}px,${y}px)`, opacity: 1 }, { transform: `translate(${x - 18}px,${y - (calm ? 0 : 46)}px)`, opacity: 0 }], { duration: 900, easing: 'ease-out' }).onfinish = () => b.remove();
  }
  function feed(kind, text) {
    const p = el('p', { className: 'k' + kind, textContent: text }), f = $('feed'); for (const q of f.children) if (q.textContent === text) q.remove(); f.append(p); while (f.childElementCount > 3) f.firstChild.remove(); setTimeout(() => p.remove(), kind === 1 ? 6500 : 3600);
  }
  // ---- Tío Skeeter ----
  function show(text, task, isBark) { const s = $('skeeter'); s.hidden = false; s.classList.toggle('bark', isBark); root.classList.toggle('lesson', !isBark); $('line').textContent = text; $('task').textContent = task; $('tnext').hidden = !!task; }
  function lesson(i) { tutStep = i; const l = C.tut[i]; if (!l) return; bark = null; let t = l[1]; show(t, touch && i === 7 ? 'Tap a build and upgrade it' : l[2], false); $('tnext').textContent = i === 12 ? 'Gracias, Tío' : 'Next'; Sound.say(l[0]); hudT = 0; }
  function sayBark(i) { if (tutStep >= 0 || seen[i] || !C.barks[i]) return; seen[i] = 1; const b = bark = { t: time }; show(C.barks[i][1], '', true); Sound.say(C.barks[i][0], () => setTimeout(() => { if (bark === b) { bark = null; $('skeeter').hidden = true; } }, 900)); }
  $('tnext').onclick = () => { W.tut_next(); events(); if (!C.tut[tutStep + 1] || tutStep === 12) endTut(); };
  $('tskip').onclick = () => { W.tut_skip(); endTut(); };
  function endTut() { tutStep = -1; root.classList.remove('lesson'); Sound.hush(); $('skeeter').hidden = true; hudT = 0; }

  // ---- showing the numbers ----
  const set = (e, t) => { if (e.textContent !== t) e.textContent = t; };
  let earned = 0, panelKey = '';
  function hud() {
    const was = S; S = json(W.hud()); if (S.phase > 1 && !over) finish(S.phase === 2); for (const [k, t] of S.msgs) feed(k, t);
    if (tutStep >= 0 && S.tut < 0) endTut();
    if (build >= 0 && S.ghost < 0) build = -1;
    set($('cash'), money(S.cash)); set($('stash'), String(S.stash)); set($('lost'), S.lost ? `${S.lost} gone` : '');
    [...$('stars').children].forEach((e, i) => e.style.setProperty('--f', Math.max(0, Math.min(1, S.heat - i)) * 100 + '%'));
    set($('price'), money(S.ship)); const h = S.hist, lo = Math.min(...h), hi = Math.max(...h, lo + 1); if (h.length > 1) $('spark').firstElementChild.setAttribute('d', 'M' + h.map((v, i) => `${(i / (h.length - 1) * 90).toFixed(1)} ${(24 - (v - lo) / (hi - lo) * 22).toFixed(1)}`).join('L'));
    for (const b of $('ship').children) b.disabled = S.stash < 2;
    const wave = S.phase === 1;
    set($('wname'), S.wave || wave ? `Wave ${S.wave}${S.endless ? '' : ' of 20'}` : 'Get ready'); set($('wsub'), S.phase > 1 ? (S.phase === 2 ? 'Plaza held' : 'Stash gone') : wave ? `${S.left} left` : S.countdown > 0 ? `Next in ${Math.ceil(S.countdown)}s` : S.income ? `+${S.income} bricks per wave` : 'Build first');
    $('boss').hidden = !S.boss; if (S.boss) { set($('boss').firstElementChild, S.boss[0]); $('boss').querySelector('i').style.transform = `scaleX(${S.boss[1]})`; }
    $('next').hidden = S.phase !== 0 || !!S.sel && innerWidth <= 760 || (tutStep >= 0 && tutStep < 5) || (innerWidth <= 760 && (S.ghost >= 0 || S.aim >= 0));
    if (S.next) { set($('ntitle'), S.title); set($('nlist'), S.next.map(([k, n]) => `${n} ${C.enemies[k]}`).join(', ')); }
    $('send').classList.toggle('hint', S.tut === 5);
    hand.forEach(k => { const b = cards[k]; b.classList.toggle('poor', S.cash < cost(k)); b.classList.toggle('on', S.ghost === k); b.classList.toggle('hint', S.ghost < 0 && (S.tut === 3 && k === 0 || S.tut === 4 && k === 1)); });
    pw.forEach((b, i) => { const cd = i < 4 ? S.cds[i] : S.down, max = i < 4 ? C.powers[i].cd : 12; b.classList.toggle('cd', cd > 0); b.classList.toggle('on', i < 4 ? S.aim === i || i === 2 && S.rage > 0 : S.pick); b.classList.toggle('hint', S.tut === 11 && i === 4 && !S.pick); b.firstChild.style.transform = `scaleY(${Math.min(1, cd / max)})`; set(b.lastChild, cd > 0 ? String(Math.ceil(cd)) : i === 3 ? '$' + S.bribe : i === 1 ? '$80' : ''); });
    [...$('ship').children].forEach(b => b.classList.toggle('hint', S.tut === 8));
    const holding = S.ghost >= 0 || S.aim >= 0 || S.pick; $('confirm').hidden = !(holding && (touch || S.warn)); $('ok').hidden = !touch || S.pick; $('no').hidden = !touch; set($('ok'), S.aim >= 0 ? 'Drop it here' : 'Build here'); $('ok').disabled = !!S.warn; set($('warn'), S.pick ? 'Tap where El Jefe should go' : S.warn);
    panel(S.sel);
    Sound.mood(S.phase !== 1 ? 0 : S.boss ? 3 : S.rage > 0 || S.stash < 10 || S.wave > 11 ? 2 : 1);
    $('streak').hidden = S.streak < 5; if (S.streak >= 5) { set($('streak').firstElementChild, 'x' + S.streak); $('streak').lastElementChild.style.transform = 'scaleX(' + S.st + ')'; }
    if (S.phase === 0 && was && was.phase === 1 && !Ch.dirty) best[S.map] = Math.max(best[S.map] || 0, S.wave), store.set('best', best);
  }
  const NOAIM = new Set(['Attack Geese', 'Tire Hill', 'La Melaza', 'Las Cobras', 'La Campana', 'Chupacabra', 'Wrecking Ball', 'El Monstruo', 'Tornado Machine', 'Tren Fantasma', 'El Quinto Sol', 'La Parca', 'Puerta del Mictlán', 'Sol Negro', 'Hippo Pen', 'Haze Vent', 'Piñata', 'El Boombox', 'Croc Pit', 'Laser Disco', 'Ojo de Dios']), AIMS = ['First', 'Strongest', 'Closest'];
  function panel(s) {
    const p = $('panel'); if (!s) { p.hidden = true; panelKey = ''; return; }
    p.hidden = false; const key = JSON.stringify([s.id, s.lvl, s.branch, s.kills, s.mode, s.hp.toFixed(1), s.down, s.buff, s.cost <= S.cash, s.sell]); if (key === panelKey) return; panelKey = key;
    const t = C.towers[s.kind], rows = [], next = (a, b, u = '') => el('dd', {}, a + u, b != null && b !== a ? el('em', { textContent: ` to ${b}${u}` }) : ''), dt = x => el('dt', { textContent: x });
    if (s.dmg > 0 && !t.sup) rows.push(dt('Damage'), next(s.dmg, s.n?.[0]));
    if (s.range > 0 && !t.sup && !t.trap && s.every > 0) rows.push(dt('Range'), next(s.range, s.n?.[1]), dt(s.every < 1 ? 'Shots a second' : 'Reload'), s.every < 1 ? next(+(1 / s.every).toFixed(1), s.n && +(1 / s.n[2]).toFixed(1)) : next(s.every, s.n?.[2], 's'));
    if (s.yield) rows.push(dt('Makes'), next(s.yield, s.n?.[3], ' bricks a wave')); if (s.heat > 0) rows.push(dt('Heat'), el('dd', { textContent: `+${s.heat} a wave` }));
    if (s.kills) rows.push(dt('Kills'), el('dd', { textContent: s.kills })); if (s.buff) rows.push(dt('El Jefe'), el('dd', { textContent: 'Watching, so they shoot faster' }));
    const up = (name, desc, b) => { const e = el('button', { className: 'up' + (S.tut === 7 ? ' hint' : ''), disabled: S.cash < s.cost, onclick() { W.upgrade(b); hudT = 0; } }, el('span', {}, el('b', { textContent: name }), el('b', { textContent: '$' + s.cost }))); if (desc) e.append(el('small', { textContent: desc })); return e; };
    const ups = t.trap ? [] : s.lvl < 2 ? [up(`Upgrade to level ${s.lvl + 2}`, '', 0)] : s.lvl === 2 ? t.branch.map((b, i) => up(b[0], b[1], i + 1)) : [];
    const foot = el('div', { className: 'row' }); if (!t.sup && !t.trap && !NOAIM.has(t.name)) foot.append(el('button', { className: 'dim', textContent: 'Aim: ' + AIMS[s.mode], onclick() { W.mode(); hudT = 0; } })); foot.append(el('button', { className: 'dim', textContent: 'Sell $' + s.sell, onclick() { W.sell(); hudT = 0; } }));
    const hp = el('div', { className: 'hp' }, el('i')); hp.firstChild.style.width = s.hp * 100 + '%'; const x = el('button', { className: 'x', textContent: '×', onclick() { choose(-1); } }); x.setAttribute('aria-label', 'Close');
    p.replaceChildren(x, el('h3', { textContent: s.lvl > 2 ? t.branch[s.branch - 1][0] : `${t.name}${t.trap ? '' : ' ' + 'I'.repeat(s.lvl + 1)}` }), hp, ...(s.down > 0 ? [el('p', { textContent: `Knocked out, back in ${s.down}s` })] : []), el('dl', {}, ...rows), ...ups, foot);
  }

  // ---- input on the field ----
  const pts = new Map(); let drag = null, pinch = null;
  canvas.oncontextmenu = e => e.preventDefault();
  canvas.onpointerdown = e => {
    Sound.start(); if (!playing || paused && !photo) return; canvas.setPointerCapture(e.pointerId); pts.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (pts.size === 2) { const [a, b] = pts.values(); pinch = { d: Math.hypot(a.x - b.x, a.y - b.y), a: Math.atan2(b.y - a.y, b.x - a.x), x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }; drag = null; return; }
    drag = { x: e.clientX, y: e.clientY, moved: 0, b: e.button, touch: e.pointerType !== 'mouse' };
    if (drag.touch && holding()) hover(e.clientX, e.clientY - 40);
  };
  const holding = () => S && (S.ghost >= 0 || S.aim >= 0);
  canvas.onpointermove = e => {
    const p = pts.get(e.pointerId); if (!p) { if (e.pointerType === 'mouse') hover(e.clientX, e.clientY); return; }
    const ox = p.x, oy = p.y; p.x = e.clientX; p.y = e.clientY;
    if (pinch && pts.size >= 2) {
      const [a, b] = pts.values(), d = Math.hypot(a.x - b.x, a.y - b.y), an = Math.atan2(b.y - a.y, b.x - a.x), x = (a.x + b.x) / 2, y = (a.y + b.y) / 2;
      if (d > 20) W.cam_zoom(pinch.d / d); let t = an - pinch.a; t = Math.atan2(Math.sin(t), Math.cos(t)); W.cam_keys(0, 0, t / 1.8, 1); W.cam_drag(pinch.x, pinch.y, x, y); pinch = { d, a: an, x, y }; return;
    }
    if (!drag) return; drag.moved += Math.abs(p.x - ox) + Math.abs(p.y - oy);
    if (drag.touch && holding()) { hover(p.x, p.y - 40); return; }
    if (!drag.touch) hover(p.x, p.y);
    if (drag.moved > 7) { if (drag.b === 2) W.cam_keys(0, 0, (p.x - ox) * .004, 1); else W.cam_drag(ox, oy, p.x, p.y); }
  };
  canvas.onpointerup = canvas.onpointercancel = e => {
    pts.delete(e.pointerId); if (pinch) { if (pts.size < 2) pinch = null; return; } const d = drag; drag = null; if (!d || e.type === 'pointercancel' || !S) return;
    if (d.moved > 7 || photo) return;
    if (d.b === 2) { if (holding() || S.sel) choose(-1); else W.patron_to(e.clientX, e.clientY); }
    else if (d.touch && holding()) return;
    else if (S.ghost >= 0) { hover(e.clientX, e.clientY); place(e.shiftKey); }
    else W.click(e.clientX, e.clientY);
    hudT = 0;
  };
  canvas.addEventListener('wheel', e => { e.preventDefault(); if (playing && (!paused || photo)) W.cam_zoom(Math.exp(Math.max(-60, Math.min(60, e.deltaY)) * .0022)); }, { passive: false });
  addEventListener('keydown', e => {
    if (Ch.up || !playing || Cd.busy || /INPUT|SELECT/.test(e.target.tagName) || e.ctrlKey || e.metaKey) return; const k = e.key.toLowerCase();
    if (photo && (k === 'p' || k === 'escape')) { $('shutter').click(); return; }
    if (k === 'p' || (k === 'escape' && (paused || !S || !(holding() || S.sel || S.pick)))) { pause(!paused); return; }
    if (paused && !photo || over) return; keys[k] = 1; if (e.repeat || photo) return; const n = /^Digit\d$/.test(e.code) ? (+e.code[5] + 9) % 10 + (e.shiftKey ? 10 : 0) : -1;
    if (n >= 0) { const k = hand[n]; if (k !== undefined) choose(build === k ? -1 : k); } else if ('zxcv'.includes(k) && k.length === 1) usePower('zxcv'.indexOf(k)); else if (k === 'j') usePower(4); else if (k === 'f') $('speed').click();
    else if (k === 'escape') choose(-1); else if (k === 'u' && S.sel && S.sel.lvl < 2) W.upgrade(0); else if ((k === 'delete' || k === 'backspace') && S.sel) W.sell();
    else if (k === ' ') { e.preventDefault(); if (S.phase === 0) W.start_wave(); } else if (k === 'enter' && tutStep >= 0 && !$('tnext').hidden && document.activeElement === document.body) $('tnext').click();
    hudT = 0; if (k === ' ' || k.startsWith('arrow')) e.preventDefault();
  });
  addEventListener('keyup', e => { delete keys[e.key.toLowerCase()]; if (e.key === 'Shift' && build >= 0) { /* keep the ghost until the next click */ } });
  addEventListener('blur', () => { keys = {}; });
  document.addEventListener('visibilitychange', () => { if (document.hidden) { if (playing) pause(true); Sound.suspend(true); } else Sound.suspend(false); });
  addEventListener('pagehide', save);

  // ---- frame ----
  // Ultra low draws fewer pixels and stretches them over the window. The buttons and texts stay sharp. `res` counts how often it had to go lower.
  let shape = '';
  function size() { let d = light ? .75 * [1, .8, .64, .5][res] : Math.min(devicePixelRatio || 1, 2); const px = innerWidth * innerHeight * d * d, most = light ? 7.5e5 * [1, .64, .41, .25][res] : small ? 3e6 : 8.4e6; if (px > most) d *= Math.sqrt(most / px); const w = Math.max(1, Math.round(innerWidth * d)), h = Math.max(1, Math.round(innerHeight * d)); if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; const f = innerWidth + 'x' + innerHeight; if (f !== shape) { shape = f; fit(); } } }
  // Frame the whole build area whatever the shape of the window.
  function fit() { if (!playing) return; W.cam_look(0, 1, Math.max(30, Math.min(62, 52 * Math.max(1, 1.45 / (innerWidth / innerHeight))))); W.cam_shift(innerWidth <= 760 ? -.02 : .06); }
  addEventListener('resize', size);
  // ---- when something breaks ----
  // The graphics card can drop everything at any time: another program, a driver update, a laptop waking up. The game waits and builds it all again.
  let dead = false, lost = 0, giveUp, swapping = null;
  canvas.addEventListener('webglcontextlost', e => {
    e.preventDefault(); const x = swapping; swapping = null; if (x) setTimeout(() => x.restoreContext(), 60); else lost++; dead = true; save(); Sound.hush(); keys = {}; $('load').className = ''; $('load').firstChild.textContent = x ? 'Changing the graphics' : 'Getting the picture back'; $('easy').hidden = light; progress(.2); $('load').hidden = false;
    clearTimeout(giveUp); giveUp = setTimeout(() => stuck('The graphics card did not come back.'), 12000);
  });
  canvas.addEventListener('webglcontextrestored', async () => {
    clearTimeout(giveUp);
    try {
      // Twice in one sitting means it is too much for this machine, so it gets an easier picture.
      if (lost > 1 && tier >= 0) { setTier(tier - 1); if (gfx !== 'auto') for (const y of pick) y.value = gfx = light ? 'ultra' : String(tier); else if (light) store.set('weak', true); lost = 1; }
      Render.reset(); due = false; if (!Render.init(canvas, W, light)) throw Error('no context'); progress(.4); await Render.core(C.models, small); progress(.8); const id = playing && S ? S.map : at; if (!await Render.map(id, C.maps[id].ground, small)) throw Error('no map'); Render.setMap();
      $('load').hidden = true; dead = false; last = performance.now(); if (playing && !over && !Cd.busy) pause(true); if (live) requestAnimationFrame(loop);
    } catch (e) { console.error(e); if (!Render.gone) stuck('The picture could not be put back together.'); }
  });
  function stuck(t) { dead = true; fail(t + ' Your run is saved from the last wave you held.'); if (!$('again2')) { const b = el('button', { id: 'again2', textContent: 'Reload', onclick() { location.reload(); } }); $('load').append(b); } }
  // The rules stopped with an error: start a fresh copy and go back to the last saved wave. Twice in a row, go to the menu.
  let fell = -1e9, mending = false;
  rescue = async () => {
    if (mending) return; mending = true; const now = performance.now(), again = now - fell < 20000; fell = now; const was = playing, run = !!store.get('run');
    try {
      Cd.end(); Sound.hush(); playing = false; over = paused = false; S = null; await wake(); let ok = false;
      if (was && run && !again) ok = await resume();
      if (ok) feed(3, 'Something broke, so you are back at the last wave you held. Sorry, jefe.'); else await home(true);
      bad = 0;
    } catch (e) { console.error(e); stuck('The game hit a wall.'); } finally { mending = false; }
  };
  let bad = 0;
  function step(dt) {
    if (due && !loading && !mending && !Cd.busy) return swap();
    time += dt; if (Cd.busy) { Cd.frame(dt); return; }
    if (playing && (!paused || photo)) { const x = (keys.d || keys.arrowright ? 1 : 0) - (keys.a || keys.arrowleft ? 1 : 0), z = (keys.s || keys.arrowdown ? 1 : 0) - (keys.w || keys.arrowup ? 1 : 0), r = (keys.e ? 1 : 0) - (keys.q ? 1 : 0); if (x || z || r) W.cam_keys(x, z, r, dt); }
    W.frame(dt, paused || over && !$('end').hidden ? 0 : playing ? speed : 1, innerWidth, innerHeight); events();
    if (playing && (hudT -= dt) <= 0) { hudT = light ? .2 : .12; hud(); }
    Render.draw(canvas.width, canvas.height);
    const f = $('skeeter'); if (!f.hidden && !paused) { const r = $('face').getBoundingClientRect(), d = canvas.width / innerWidth; if (r.width > 4) { W.skeeter(time, Sound.talk(), r.width / r.height); Render.studio(Math.round(r.left * d), Math.round((innerHeight - r.bottom) * d), Math.round(r.width * d), Math.round(r.height * d), [.86, .34, .2]); } }
  }
  function loop(now) {
    if (dead) return; requestAnimationFrame(loop); const raw = (now - last) / 1000; last = now; if (raw <= 0 || down || mending) return;
    // Behind a menu, Ultra low redraws the field only 20 times a second, which leaves the machine free for the menu.
    held += raw; const idle = light && (!playing || paused) && !photo && !Cd.busy; if (idle && held < .048) return; const dt = Math.min(held, .1); held = 0;
    // One bad frame is skipped. A lot of them in a row means the state is broken.
    try { step(dt); bad = 0; } catch (e) { if (bad++ < 3) console.error(e); if (bad === 40) { down = true; rescue(e); } }
    if (idle || raw > 2 || due || dead) return; tierT += raw; slow = slow * .97 + raw * .03;
    if (light) { if (tierT > 3 && slow > .036 && res < 3) { res++; slow = tierT = 0; size(); } }
    else if (gfx === 'auto' && (tier > 0 ? tierT > 2.5 && slow > .026 : tierT > 4 && slow > .036)) { if (!tier) { store.set('weak', true); if (playing) feed(1, 'Switching to Ultra low graphics so the game runs smoothly.'); } setTier(tier - 1); }
  }
  setTier(light ? -1 : gfx === 'auto' ? (small ? 1 : 2) : +gfx); size(); progress(.9); await home(true); $('load').hidden = true;
  let live = false;
  window.__plomo = { W, step, stop() { dead = true; }, resume, Ch, get down() { return down; }, get tier() { return tier; }, get S() { return S; }, hud, begin, Cd, C, Render, visit };
  if (!/[#&]still/.test(location.hash)) { live = true; requestAnimationFrame(t => { last = t; loop(t); }); }
})();
