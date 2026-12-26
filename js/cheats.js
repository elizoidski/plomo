// El Espejo Negro: the menu behind the Konami code. Nothing here is saved; closing the game forgets it all.
'use strict';
window.makeCheats = ({ W, C, $, el, calm, Cd, live, act, flash }) => {
  // Key, name, what it does, bit in the rules (src/sim.rs, mod cheat), and the group it sits in.
  const L = [
    ['pesos', 'Infinite pesos', 'Open packs all night. Your own pesos stay where they are.', 0, 'Cards'],
    ['key', 'Master key', 'All 80 builds are yours, even the ones nobody talks about.', 0, 'Cards'],
    ['loaded', 'Loaded deck', 'Every pack hides a secret build. New ones first.', 0, 'Cards'],
    ['crown', 'Triple gold', 'Every build carries three gold stars.', 0, 'Cards'],
    ['cash', 'Infinite cash', 'The money never goes below $999,999.', 1, 'Firepower'],
    ['one', 'One shot', 'Anything you hit is finished.', 4, 'Firepower'],
    ['rapid', 'Rapid fire', 'Every build shoots four times as fast.', 8, 'Firepower'],
    ['far', 'Long arms', 'Double the range for everybody.', 16, 'Firepower'],
    ['wait', 'No waiting', 'Powers are ready again right away.', 32, 'Firepower'],
    ['safe', 'Untouchable', 'They reach the stash and leave with nothing.', 2, 'The streets'],
    ['cold', 'Cold trail', 'Heat stays at zero.', 64, 'The streets'],
    ['any', 'Build anywhere', 'On the road, on the water, on top of each other.', 128, 'The streets'],
    ['honey', 'Honey road', 'Everybody walks at half speed.', 256, 'The streets'],
    ['burro', 'Burro parade', 'Golden burros, one after another.', 512, 'The streets'],
    ['triple', 'Three to one', 'Three times the police. Good luck.', 4096, 'The streets'],
    ['giant', 'Giants', 'The police come twice as tall.', 1024, 'Another world'],
    ['ants', 'Ants', 'The police come very, very small.', 2048, 'Another world'],
    ['hyper', 'Hyperspeed', 'The speed button goes up to 8x.', 0, 'Another world'],
    ['noir', 'Noir', 'Black, white, and a lot of shadow.', 0, 'Another world'],
    ['night', 'Night vision', 'See it the way the helicopters do.', 0, 'Another world'],
    ['fever', 'Fever dream', 'The colors stop behaving.', 0, 'Another world'],
  ];
  const DO = [['Erase everyone', 0], ['Skip five waves', 1], ['Call a boss', 2], ['50 more bricks', 3]], SOLO = [['giant', 'ants'], ['noir', 'night', 'fever']], FAIR = new Set(['pesos', 'loaded', 'hyper', 'noir', 'night', 'fever', 'giant', 'ants']);
  const on = new Set(), rows = {}; let found = false, dirty = false, back = null;
  const EYE = '<svg viewBox="0 0 120 120" aria-hidden="true"><defs><radialGradient id="obs" cx=".36" cy=".3" r=".9"><stop offset="0" stop-color="#4a4760"/><stop offset=".22" stop-color="#17151f"/><stop offset=".75" stop-color="#050408"/><stop offset="1" stop-color="#2a2836"/></radialGradient></defs><circle cx="60" cy="60" r="44" fill="url(#obs)"/><g fill="none" stroke="currentColor"><circle cx="60" cy="60" r="44" stroke-width="1.500"/><circle cx="60" cy="60" r="52" stroke-width=".600" stroke-dasharray="1 5.200"/><path stroke-width="1.200" d="M26 60q34-31 68 0q-34 31-68 0z"/><circle cx="60" cy="60" r="10.500" stroke-width="1.200"/></g><path fill="currentColor" d="M60 51q4.500 9 0 18q-4.500-9 0-18z"/><g stroke="currentColor" stroke-width="1.200"><path d="M60 2v9M60 109v9M2 60h9M109 60h9M19 19l6 6M95 95l6 6M101 19l-6 6M25 95l-6 6"/></g></svg>';
  const box = el('section', { id: 'mirror', hidden: true }); box.setAttribute('role', 'dialog'); box.setAttribute('aria-modal', 'true'); box.setAttribute('aria-labelledby', 'mname');
  const list = el('div', { id: 'mlist' }), acts = el('div', { id: 'macts' }), eye = el('div', { id: 'meye', innerHTML: EYE }), name = el('h2', { id: 'mname', textContent: 'El Espejo Negro' }), line = el('p', { id: 'mline' });
  const off = el('button', { className: 'quiet', textContent: 'Everything off', onclick() { [...on].forEach(k => set(k, false)); Sound.dark(1); } }), bye = el('button', { className: 'quiet', id: 'mbye', textContent: 'Leave no trace', onclick: shut });
  box.append(el('div', { className: 'slab l' }), el('div', { className: 'slab r' }), el('div', { className: 'seam' }), el('div', { id: 'mroom' }, el('header', {}, eye, name, line), acts, list, el('footer', {}, el('p', { textContent: 'It all ends when you close the game. Runs that bend the rules do not count for trophies or records.' }), el('div', {}, off, bye)))); document.body.append(box);
  const groups = {};
  for (const [k, n, d, , g] of L) {
    if (!groups[g]) { groups[g] = el('div', { className: 'mgroup' }, el('h3', { textContent: g })); list.append(groups[g]); }
    const b = rows[k] = el('button', { className: 'mrow', onclick() { set(k, !on.has(k)); Sound.dark(on.has(k) ? 2 : 1); } }, el('span', {}, el('b', { textContent: n }), el('small', { textContent: d })), el('i')); b.setAttribute('role', 'switch'); b.setAttribute('aria-checked', 'false'); groups[g].append(b);
  }
  for (const [n, k] of DO) acts.append(el('button', { className: 'mact', textContent: n, onclick() { W.cheat_do(k); dirty = true; Sound.dark(3); shut(); act(); } }));
  const bits = () => L.reduce((n, [k, , , b]) => on.has(k) ? n | b : n, 0);
  function set(k, v) {
    v ? on.add(k) : on.delete(k); if (v) for (const s of SOLO) if (s.includes(k)) for (const o of s) if (o !== k && on.delete(o)) paint(o);
    if (v && live() && !FAIR.has(k)) dirty = true; paint(k); W.set_cheats(bits()); Cd.bend({ rich: on.has('pesos'), key: on.has('key'), loaded: on.has('loaded'), crown: on.has('crown') });
    for (const s of ['noir', 'night', 'fever']) document.body.classList.toggle('see-' + s, on.has(s)); act();
  }
  const paint = k => { rows[k].setAttribute('aria-checked', on.has(k)); };
  // Words arrive as noise and settle into place.
  function settle(node, text, t0) {
    if (calm) { node.textContent = text; return; } const G = '◆◇▲△●○■□╳⌇⟡⌖'; let t = -t0; clearInterval(node.tick); node.textContent = '';
    node.tick = setInterval(() => { t++; if (t < 0) return; let s = ''; for (let i = 0; i < text.length; i++) s += i < t - 4 ? text[i] : i < t + 3 ? text[i] === ' ' ? ' ' : G[Math.random() * G.length | 0] : ''; node.textContent = s; if (t > text.length + 5) { node.textContent = text; clearInterval(node.tick); } }, 28);
  }
  function open() {
    if (!box.hidden) return; const first = !found; found = true; back = document.activeElement; Sound.start(); Sound.dark(0); acts.hidden = !live(); box.hidden = false; box.className = ''; void box.offsetWidth; box.classList.add('open');
    name.setAttribute('aria-label', 'El Espejo Negro'); settle(name, 'El Espejo Negro', 22); settle(line, first ? 'So you know the way in.' : 'Back again.', 40); $('mroom').scrollTop = 0; (calm ? f => f() : f => setTimeout(f, 900))(() => rows.pesos.focus({ preventScroll: true })); secret.hidden = false;
  }
  function shut() { if (box.hidden) return; box.classList.remove('open'); box.classList.add('shut'); Sound.dark(4); setTimeout(() => { box.hidden = true; box.className = ''; back?.focus?.({ preventScroll: true }); }, calm ? 0 : 420); }
  // The light on the glass follows the hand, and the eye looks at it.
  box.addEventListener('pointermove', e => { box.style.setProperty('--x', e.clientX + 'px'); box.style.setProperty('--y', e.clientY + 'px'); const r = eye.getBoundingClientRect(), x = e.clientX - r.left - r.width / 2, y = e.clientY - r.top - r.height / 2, d = Math.hypot(x, y) || 1, k = Math.min(1, d / 300) * 5; eye.style.setProperty('--ex', x / d * k + 'px'); eye.style.setProperty('--ey', y / d * k * .5 + 'px'); });
  // Once found, a mark with no name sits in the pause menu, and on the main menu.
  const secret = el('button', { id: 'mmark', hidden: true, innerHTML: EYE, onclick: open }); secret.setAttribute('aria-label', 'El Espejo Negro'); $('menu').firstElementChild.append(secret);
  const CODE = 'arrowup,arrowup,arrowdown,arrowdown,arrowleft,arrowright,arrowleft,arrowright,b,a'; let typed = [];
  addEventListener('keydown', e => {
    if (!box.hidden) { if (e.key === 'Escape') { e.preventDefault(); e.stopImmediatePropagation(); shut(); } else if (e.key === 'Tab') { const f = [...box.querySelectorAll('button')].filter(b => b.offsetParent), i = f.indexOf(document.activeElement); if (e.shiftKey && i <= 0) { e.preventDefault(); f.at(-1).focus(); } else if (!e.shiftKey && i === f.length - 1) { e.preventDefault(); f[0].focus(); } } else if (/^Arrow(Up|Down)$/.test(e.key)) { const f = [...box.querySelectorAll('.mrow')], i = f.indexOf(document.activeElement); e.preventDefault(); f[(i + (e.key === 'ArrowDown' ? 1 : f.length - 1)) % f.length].focus(); } e.stopPropagation(); return; }
    if (e.repeat || $('title').hidden || Cd.busy) return; typed = [...typed, String(e.key).toLowerCase()].slice(-10); if (typed.join() === CODE) { typed = []; e.preventDefault(); open(); }
  }, true);
  return { open, shut, on: k => on.has(k), get up() { return !box.hidden; }, get found() { return found; }, get dirty() { return dirty; }, apply() { W.set_cheats(bits()); dirty = [...on].some(k => !FAIR.has(k)); }, set, L };
};
