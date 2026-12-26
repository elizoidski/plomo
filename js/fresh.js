// Start fresh: puts the progress in this browser aside and begins from zero. Anything put aside can be brought back here.
'use strict';
(() => {
  const $ = id => document.getElementById(id), P = 'plomo.', KEYS = ['own', 'cards', 'pesos', 'dry', 'dry2', 'deck', 'totals', 'trophies', 'run', 'best', 'map', 'diff'];
  const get = k => { try { return JSON.parse(localStorage.getItem(P + k)); } catch { return null; } };
  const size = o => o && typeof o === 'object' ? Object.keys(o).length : 0, builds = s => size(s.cards) || size(s.own);
  const kept = () => { const l = get('aside'); return Array.isArray(l) ? l.filter(e => e && e.data) : []; };
  const now = () => { const s = {}; for (const k of KEYS) { const v = get(k); if (v !== null) s[k] = v; } return s; };
  const fresh = window.Fresh = { done: false };

  // Write the copy first and read it back. Only then does the current progress change.
  function swap(back) {
    const list = kept(), cur = now(); let next = list.filter(e => !back || e.at !== back.at);
    if (builds(cur) > 9 || size(cur.best) || cur.run) next.unshift({ at: Date.now(), data: cur });
    while (next.length > 8) next.splice(next.reduce((low, e, i) => builds(e.data) < builds(next[low].data) ? i : low, next.length - 1), 1);
    try {
      const want = JSON.stringify(next), was = localStorage.getItem(P + 'aside'); localStorage.setItem(P + 'aside', want);
      if (localStorage.getItem(P + 'aside') !== want) { if (was) localStorage.setItem(P + 'aside', was); throw 0; }
      fresh.done = true;
      for (const k of KEYS) localStorage.removeItem(P + k);
      if (back) for (const k of KEYS) if (back.data[k] !== undefined) localStorage.setItem(P + k, JSON.stringify(back.data[k]));
    } catch {
      if (!fresh.done) { $('fnote').textContent = 'This browser does not keep progress. Reload the page and you start from zero.'; return; }
    }
    $('fnote').textContent = 'Done. If the page does not reload by itself, reload it.'; for (const b of $('fresh').querySelectorAll('button')) b.disabled = true;
    location.reload();
  }
  function open() {
    $('fnote').textContent = ''; const l = kept(); $('fback').hidden = !l.length;
    $('flist').replaceChildren(...l.map(e => {
      const b = document.createElement('button'), n = builds(e.data); b.className = 'dim';
      b.textContent = `${n} builds, ${Math.floor(e.data.pesos) || 0} pesos, ${new Date(e.at).toLocaleString([], { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' })}`;
      b.onclick = () => swap(e); return b;
    }));
    $('fresh').hidden = false; $('fresh').scrollTop = 0; $('fno').focus();
  }
  $('tofresh').onclick = open; $('fyes').onclick = () => swap(null); $('fno').onclick = () => { $('fresh').hidden = true; $('tofresh').focus(); };
  $('fresh').addEventListener('keydown', e => { if (e.key === 'Escape') { e.stopPropagation(); $('fno').click(); } });
})();
