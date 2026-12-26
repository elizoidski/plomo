// Trophies: goals that pay pesos once. Progress is kept in this browser with the cards.
'use strict';
window.makeTrophies = ({ $, el, store, Cd, feed, Sound }) => {
  // Name, goal in words, pesos, goal, and how far along a player is. Only real games count, not the lessons.
  const L = [
    ['First night', 'Hold 5 waves on any map', 80, 5, t => t.wave], ['Home turf', 'Win any map', 200, 1, t => t.maps],
    ['Road trip', 'Win on 4 different maps', 350, 4, t => t.maps], ['Half the country', 'Win on 8 different maps', 600, 8, t => t.maps], ['Jefe de jefes', 'Win on all 13 maps', 1500, 13, t => t.maps],
    ['War stories', 'Win once on Cartel War', 500, 1, t => t.hard], ['Night shift', 'Reach wave 30 in endless', 400, 30, t => t.wave],
    ['Party animal', 'Pop a golden burro', 100, 1, t => t.burros], ['Donkey business', 'Pop 10 golden burros', 400, 10, t => t.burros],
    ['On a roll', 'Get a streak of 25 quick kills', 150, 25, t => t.streak], ['Unstoppable', 'Get a streak of 80 quick kills', 350, 80, t => t.streak],
    ['Air mail', 'Ship 300 bricks in all', 200, 300, t => t.shipped], ['Bad neighborhood', 'Stop 5,000 enemies in all', 400, 5000, t => t.kills],
    ['Not one brick', 'Win a map without losing a brick', 600, 1, t => t.clean], ['Collector', 'Own 25 different builds', 250, 25, () => Cd.own.size], ['Full garage', 'Own 50 different builds', 1000, 50, () => Cd.own.size],
    ['Big spender', 'Own 75 different builds', 1500, 75, () => Cd.own.size], ['It is real', 'Find a secret build', 500, 1, () => Cd.secrets], ['Gold teeth', 'Collect 30 gold stars', 600, 30, () => Cd.shine],
  ];
  const T = { wave: 0, maps: 0, hard: 0, burros: 0, streak: 0, shipped: 0, kills: 0, clean: 0, won: {}, ...store.get('totals', {}) }, got = new Set(store.get('trophies', []));
  const last = { kills: 0, shipped: 0, burros: 0 }, num = n => n.toLocaleString('en-US');
  // Totals only grow by what happened since the last look, so continuing a saved run does not count things twice.
  const start = S => { for (const k in last) last[k] = S[k] || 0; };
  function look(S, won) {
    for (const k in last) { T[k] += Math.max(0, S[k] - last[k]); last[k] = S[k]; }
    T.wave = Math.max(T.wave, S.phase === 3 ? S.wave - 1 : S.wave); T.streak = Math.max(T.streak, S.top);
    if (won) { T.won[S.map] = 1; T.maps = Object.keys(T.won).length; if (S.diff === 2) T.hard = 1; if (!S.lost) T.clean = 1; }
    store.set('totals', T); pay();
  }
  function pay() {
    for (const [i, [name, , pesos, goal, f]] of L.entries()) if (!got.has(i) && f(T) >= goal) {
      got.add(i); store.set('trophies', [...got]); Cd.earn(pesos); feed(4, 'Trophy: ' + name + '. +' + pesos + ' pesos'); Sound.play(49, 0, 1);
    }
  }
  function open() {
    pay();
    $('tgrid').replaceChildren(...L.map(([name, what, pesos, goal, f], i) => {
      const n = Math.min(goal, f(T)), ok = got.has(i), bar = el('i'); bar.style.width = n / goal * 100 + '%';
      return el('li', { className: ok ? 'got' : '' }, el('b', { textContent: name }), el('em', { textContent: ok ? 'Paid' : pesos + ' pesos' }), el('span', { textContent: what }), el('div', {}, bar), el('small', { textContent: num(n) + ' of ' + num(goal) }));
    }));
    $('tcount').textContent = got.size + ' of ' + L.length + ' on the shelf. Each one pays once.'; $('trophies').hidden = false; $('trophies').scrollTop = 0;
  }
  $('tdone').onclick = () => { $('trophies').hidden = true; };
  return { start, look, open, get n() { return got.size; }, total: L.length };
};
