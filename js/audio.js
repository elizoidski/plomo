// Every sound is synthesised here except Tío Skeeter's recorded lines.
'use strict';
window.Sound = (() => {
  let ac, master, sfx, mus, voice, pack, noise, an, data, last = {}, vols = { sfx: .8, mus: .55, voice: 1 }, step = 0, nextT = 0, mood = 0, timer, speaking = null, fake = 0, echo;
  const N = m => 440 * 2 ** ((m - 69) / 12);
  function start() {
    if (ac) { if (ac.state === 'suspended') ac.resume(); return; }
    const C = window.AudioContext || window.webkitAudioContext; if (!C) return;
    ac = new C(); master = ac.createDynamicsCompressor(); master.threshold.value = -14; master.ratio.value = 5; master.connect(ac.destination);
    [sfx, mus, voice] = [0, 1, 2].map(() => { const g = ac.createGain(); g.connect(master); return g; });
    noise = ac.createBuffer(1, ac.sampleRate * 2, ac.sampleRate); const d = noise.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    an = ac.createAnalyser(); an.fftSize = 512; data = new Float32Array(512); an.connect(voice);
    echo = ac.createDelay(1); echo.delayTime.value = .29; const fb = ac.createGain(); fb.gain.value = .32; const lp = ac.createBiquadFilter(); lp.frequency.value = 1800;
    echo.connect(lp); lp.connect(fb); fb.connect(echo); lp.connect(sfx);
    // Pack sounds go through a small dry room, so they sit in front of you and not inside your head.
    pack = ac.createGain(); pack.connect(sfx); const room = ac.createConvolver(), wet = ac.createGain(), ir = ac.createBuffer(2, ac.sampleRate * .32 | 0, ac.sampleRate); wet.gain.value = .3; room.normalize = true;
    for (const c of [0, 1]) { const q = ir.getChannelData(c); let lo = 0; for (let i = 0; i < q.length; i++) { const u = i / q.length; lo += ((Math.random() * 2 - 1) - lo) * (.75 - u * .6); q[i] = lo * (1 - u) ** 4 * (i < ac.sampleRate * .004 ? 0 : 1); } } room.buffer = ir; pack.connect(room); room.connect(wet); wet.connect(sfx);
    apply(); nextT = ac.currentTime + .1; timer = setInterval(music, 60);
  }
  function apply() { if (!ac) return; sfx.gain.value = vols.sfx * .7; voice.gain.value = vols.voice * 1.5; duck(); }
  function duck() { if (ac) mus.gain.setTargetAtTime(vols.mus * (speaking ? .16 : .42), ac.currentTime, .15); }
  function env(g, t, a, d, v) { g.gain.setValueAtTime(0.0001, t); g.gain.linearRampToValueAtTime(v, t + a); g.gain.exponentialRampToValueAtTime(.0001, t + a + d); }
  function hiss(o) { // filtered noise burst
    const t = o.t || ac.currentTime, s = ac.createBufferSource(), f = ac.createBiquadFilter(), g = ac.createGain();
    s.buffer = noise; s.playbackRate.value = o.r || 1; f.type = o.type || 'lowpass'; f.Q.value = o.q || .7;
    f.frequency.setValueAtTime(o.f, t); if (o.f2) f.frequency.exponentialRampToValueAtTime(o.f2, t + o.d);
    env(g, t, o.a || .002, o.d, o.v); s.connect(f); f.connect(g); out(g, o); s.start(t, Math.random() * 1.5); s.stop(t + o.d + (o.a || 0) + .05);
  }
  function tone(o) {
    const t = o.t || ac.currentTime, s = ac.createOscillator(), g = ac.createGain(); s.type = o.type || 'sine';
    s.frequency.setValueAtTime(o.f, t); if (o.f2) s.frequency.exponentialRampToValueAtTime(o.f2, t + (o.fd || o.d));
    env(g, t, o.a || .003, o.d, o.v); let n = g;
    if (o.lp) { const f = ac.createBiquadFilter(); f.frequency.setValueAtTime(o.lp, t); f.Q.value = o.q || 1; if (o.lp2) f.frequency.exponentialRampToValueAtTime(o.lp2, t + o.d); s.connect(f); f.connect(g); } else s.connect(g);
    out(n, o); s.start(t); s.stop(t + o.d + (o.a || 0) + .05);
  }
  function out(n, o) {
    const dst = o.to || sfx;
    if (o.pan != null && ac.createStereoPanner) { const p = ac.createStereoPanner(); p.pan.value = Math.max(-1, Math.min(1, o.pan)); n.connect(p); p.connect(dst); } else n.connect(dst);
    if (o.echo) n.connect(echo);
  }
  const S = {
    1: (p, v) => { hiss({ f: 3200, f2: 500, d: .09, v: .22 * v, pan: p }); tone({ f: 190, f2: 60, d: .06, v: .18 * v, pan: p }); },
    2: (p, v) => { hiss({ f: 2100, f2: 260, d: .12, v: .26 * v, pan: p }); tone({ type: 'triangle', f: 130, f2: 42, d: .1, v: .32 * v, pan: p }); },
    3: (p, v) => { hiss({ type: 'bandpass', f: 500, f2: 2600, d: .5, v: .4 * v, q: .8, pan: p }); tone({ f: 120, f2: 40, d: .2, v: .4, pan: p }); },
    4: (p, v) => { const k = Math.min(1.3, .35 + v * .2); hiss({ f: 1500, f2: 60, d: .5 + v * .2, v: .75 * k, pan: p, echo: v > 2 }); tone({ f: 95, f2: 26, d: .4 + v * .12, v: .85 * k, pan: p }); hiss({ type: 'highpass', f: 2500, d: .08, v: .22 * k, pan: p }); },
    5: (p) => { hiss({ f: 6000, f2: 300, d: .3, v: .5, pan: p, echo: 1 }); tone({ f: 260, f2: 45, d: .16, v: .4, pan: p }); },
    6: (p) => hiss({ type: 'bandpass', f: 420, f2: 700, d: .16, v: .16, q: .5, a: .04, pan: p }),
    7: (p) => { tone({ f: 150, f2: 38, d: .26, v: .7, pan: p }); hiss({ f: 700, f2: 120, d: .2, v: .3, pan: p }); },
    8: (p) => hiss({ type: 'bandpass', f: 900, f2: 3400, d: .6, v: .3, q: 1.4, pan: p }),
    9: (p, v) => { if (v === 99) { [0, 1, 2, 3, 4, 5].forEach(i => tone({ t: ac.currentTime + i * .055, type: 'triangle', f: N(76 + [0, 4, 7, 12, 16, 19][i]), d: .3, v: .14 })); } else tone({ type: 'triangle', f: 1300 + Math.min(v, 60) * 8, f2: 1900, d: .07, v: .05, pan: p }); },
    10: () => { [0, .11].forEach(t => tone({ t: ac.currentTime + t, type: 'square', f: 880, f2: 660, d: .09, v: .13, lp: 2400 })); },
    11: () => { [0, .16, .32].forEach((t, i) => tone({ t: ac.currentTime + t, type: 'sawtooth', f: 420 - i * 90, d: .2, v: .17, lp: 1600 })); },
    12: () => { [0, .5].forEach(t => { tone({ t: ac.currentTime + t, type: 'sawtooth', f: 520, f2: 920, fd: .25, d: .48, a: .03, v: .11, lp: 1500, echo: 1 }); }); },
    13: () => { [0, .55, 1.1].forEach((t, i) => { tone({ t: ac.currentTime + t, type: 'sawtooth', f: N(38 - i), d: .7, v: .4, lp: 900, lp2: 130, echo: 1 }); tone({ t: ac.currentTime + t, type: 'sawtooth', f: N(44 - i), d: .7, v: .22, lp: 1100, lp2: 160 }); }); },
    14: () => { hiss({ f: 900, f2: 200, d: .12, v: .45 }); tone({ f: 170, f2: 70, d: .14, v: .5 }); hiss({ t: ac.currentTime + .09, f: 2500, d: .05, v: .2 }); },
    15: (p, v) => [0, 4, 7, 12].slice(0, v + 1).forEach((n, i) => tone({ t: ac.currentTime + i * .07, type: 'square', f: N(64 + n), d: .22, v: .12, lp: 3000 })),
    16: () => [1500, 2100, 1700].forEach((f, i) => tone({ t: ac.currentTime + i * .05, type: 'triangle', f, d: .12, v: .13 })),
    17: () => tone({ type: 'square', f: 150, f2: 105, d: .16, v: .14, lp: 900 }),
    18: (p, v) => { if (v === 2) { tone({ type: 'sawtooth', f: 90, f2: 900, d: 1, v: .3, lp: 400, lp2: 5000, echo: 1 }); hiss({ type: 'highpass', f: 900, f2: 7000, d: .9, a: .2, v: .25 }); } else [0, 1, 2, 3, 4].forEach(i => tone({ t: ac.currentTime + i * .06, type: 'triangle', f: 1400 + i * 190, d: .13, v: .13 })); },
    19: (p) => { tone({ type: 'sawtooth', f: 95, f2: 55, d: .8, a: .05, v: .55, lp: 600, q: 6, pan: p, echo: 1 }); tone({ type: 'square', f: 62, f2: 40, d: .8, a: .05, v: .3, lp: 380, pan: p }); },
    20: () => [0, 4, 7, 12, 7, 12, 16, 19].forEach((n, i) => { tone({ t: ac.currentTime + i * .13, type: 'sawtooth', f: N(60 + n), d: .4, v: .16, lp: 2600, echo: 1 }); }),
    21: () => [0, -2, -4, -7, -12].forEach((n, i) => tone({ t: ac.currentTime + i * .28, type: 'sawtooth', f: N(57 + n), d: .6, v: .2, lp: 1100 })),
    22: () => [0, .14].forEach(t => tone({ t: ac.currentTime + t, type: 'square', f: 330, f2: 210, d: .13, v: .16, lp: 1500 })),
    23: (p, v) => { tone({ type: 'sawtooth', f: v ? 78 : 66, f2: v ? 120 : 98, d: v ? 3 : 2.6, a: .7, v: .26, lp: 480 }); tone({ type: 'sawtooth', f: v ? 81 : 69, f2: v ? 124 : 101, d: v ? 3 : 2.6, a: .7, v: .2, lp: 480 }); },
    24: (p) => hiss({ type: 'bandpass', f: 340, f2: 240, d: .7, a: .2, v: .07, q: 2, pan: p }),
    26: () => [0, 7, 12, 16].forEach((n, i) => tone({ t: ac.currentTime + i * .1, type: 'triangle', f: N(67 + n), d: .5, v: .16, echo: 1 })),
    28: () => { tone({ f: 420, f2: 700, d: .1, v: .2 }); hiss({ f: 1200, d: .06, v: .15 }); },
    30: (p, v) => { hiss({ f: 2600, f2: 450, d: .08, v: .24, pan: p }); tone({ type: 'triangle', f: 700, f2: 320, d: .07, v: .08, pan: p }); },
    32: (p, v) => { ({ 1: () => { hiss({ f: 300, f2: 900, d: 2.2, a: .5, v: .7, echo: 1 }); tone({ f: 60, f2: 32, d: 2, a: .3, v: .6 }); }, 3: () => { tone({ f: 70, f2: 24, d: 1.8, v: .9 }); hiss({ f: 700, f2: 80, d: 1.6, v: .7, echo: 1 }); }, 5: () => hiss({ f: 500, f2: 1600, d: 2, a: .8, v: .5 }), 6: () => { hiss({ f: 5000, f2: 120, d: 1.6, v: .8, echo: 1 }); tone({ f: 70, f2: 28, d: 1.4, v: .7 }); }, 7: () => { for (let i = 0; i < 14; i++) hiss({ t: ac.currentTime + i * .1, type: 'bandpass', f: 1800 + i % 2 * 700, d: .04, v: .3, q: 5 }); }, 8: () => [0, 3, 7, 10].forEach((n, i) => tone({ t: ac.currentTime + i * .16, f: N(74 + n), f2: N(75 + n), d: 1.2, a: .3, v: .13, echo: 1 })), 9: () => hiss({ type: 'bandpass', f: 500, f2: 900, d: 3.5, a: 1, v: .5, q: .8 }), 10: () => { tone({ f: 300, f2: 1400, d: 1.4, a: .1, v: .2, echo: 1 }); tone({ f: 306, f2: 1420, d: 1.4, a: .1, v: .2 }); } }[v] || (() => {}))(); },
    33: (p, v) => { for (let i = 0; i < 5; i++) hiss({ t: ac.currentTime + i * .025, type: 'bandpass', f: 1500 + Math.random() * 5000, d: .03, v: .22 * v, q: 3, pan: p }); tone({ type: 'sawtooth', f: 110, f2: 60, d: .16 * v, v: .22, lp: 2600, pan: p }); },
    34: (p) => { hiss({ f: 1700, f2: 260, d: .18, v: .4, pan: p }); tone({ f: 240, f2: 80, d: .1, v: .25, pan: p }); },
    35: (p) => [0, .13].forEach(t => { tone({ t: ac.currentTime + t, type: 'sawtooth', f: 420, f2: 190, d: .09, v: .2, lp: 1500, q: 3, pan: p }); hiss({ t: ac.currentTime + t, type: 'bandpass', f: 900, d: .06, v: .14, pan: p }); }),
    36: (p) => hiss({ type: 'highpass', f: 2600, f2: 7000, d: .13, a: .02, v: .22, pan: p }),
    37: (p) => tone({ type: 'sawtooth', f: 1500, f2: 420, d: .09, v: .06, lp: 4200, pan: p }),
    38: (p) => { [2100, 2800, 3600].forEach((f, i) => tone({ t: ac.currentTime + i * .03, f, f2: f * 1.1, d: .25, v: .09, pan: p })); hiss({ type: 'highpass', f: 5000, d: .15, v: .16, pan: p }); },
    39: (p) => { for (const f of [330, 334, 495]) tone({ f, f2: f * 1.9, d: 1.3, a: .15, v: .11, pan: p, echo: 1 }); },
    40: (p) => tone({ type: 'sawtooth', f: 215, f2: 240, d: .22, a: .05, v: .06, lp: 1200, pan: p }),
    41: (p) => { tone({ type: 'square', f: 55, d: .6, a: .05, v: .3, lp: 300, pan: p }); tone({ t: ac.currentTime + 1.5, f: 90, f2: 35, d: .3, v: .6, pan: p }); },
    42: (p) => { hiss({ f: 2600, f2: 400, d: .07, v: .5, pan: p }); tone({ f: 150, f2: 60, d: .12, v: .5, pan: p }); hiss({ t: ac.currentTime + .08, f: 900, f2: 200, d: .25, v: .3, pan: p }); },
    // The burro: two brays, then coins raining down.
    47: () => { const t = ac.currentTime; for (const [a, f, f2, d] of [[0, 520, 880, .22], [.24, 430, 210, .34], [.62, 500, 840, .2], [.84, 400, 190, .4]]) { tone({ t: t + a, type: 'sawtooth', f, f2, d, a: .02, v: .2, lp: 1500, q: 5 }); hiss({ t: t + a, type: 'bandpass', f: f * 2, d, v: .1 }); } for (let i = 0; i < 22; i++) tone({ t: t + .1 + Math.random() * 1.3, type: 'triangle', f: 1700 + Math.random() * 2300, d: .12, v: .07, echo: 1 }); hiss({ t, type: 'lowpass', f: 900, f2: 200, d: .3, v: .5 }); },
    48: () => [0, 4, 7, 12].forEach((n, i) => tone({ t: ac.currentTime + i * .055, type: 'triangle', f: 660 * 2 ** (n / 12), d: .14, v: .13 })),
    49: () => [[0, 0], [.12, 0], [.24, 0], [.36, 5], [.62, 4], [.78, 5], [.94, 9]].forEach(([a, n]) => { for (const [k, v] of [[1, .13], [1.5, .06], [2, .05]]) tone({ t: ac.currentTime + a, type: 'sawtooth', f: 392 * k * 2 ** (n / 12), d: a > .9 ? .6 : .16, a: .01, v, lp: 2400 }); }),
    // Bell, truck horn, train whistle, frog, roar, clock, scythe, the door, water.
    50: (p) => { for (const [k, v, d] of [[1, .3, 2.6], [2.02, .2, 1.9], [2.41, .16, 1.5], [3.01, .12, 1.1], [4.17, .08, .7], [5.4, .05, .4]]) tone({ f: 294 * k, d, v, pan: p, echo: 1 }); hiss({ type: 'bandpass', f: 2400, d: .04, v: .3, pan: p }); },
    51: (p) => { for (const f of [233, 294, 349]) tone({ type: 'sawtooth', f, d: .5, a: .03, v: .13, lp: 1700, pan: p }); tone({ type: 'sawtooth', f: 62, f2: 105, d: .8, a: .1, v: .3, lp: 500, pan: p }); },
    52: (p) => { for (const f of [440, 523, 659, 698]) for (const [a, d] of [[0, .3], [.4, 1.1]]) tone({ t: ac.currentTime + a, type: 'triangle', f, f2: f * .97, d, a: .06, v: .1, pan: p, echo: 1 }); hiss({ type: 'bandpass', f: 2600, d: 1.4, a: .05, v: .16, pan: p }); },
    53: (p) => [0, .13].forEach((t, i) => tone({ t: ac.currentTime + t, type: 'sawtooth', f: 105 + i * 30, f2: 190 + i * 40, d: .11, a: .02, v: .3, lp: 900, q: 7, pan: p })),
    54: (p) => { tone({ type: 'sawtooth', f: 88, f2: 48, d: 1, a: .08, v: .45, lp: 700, q: 4, pan: p, echo: 1 }); tone({ type: 'sawtooth', f: 93, f2: 44, d: 1, a: .08, v: .3, lp: 500, pan: p }); hiss({ type: 'bandpass', f: 420, f2: 240, d: .9, a: .1, v: .4, q: 1.5, pan: p }); },
    55: (p) => { [0, .22, .44, .66].forEach((t, i) => hiss({ t: ac.currentTime + t, type: 'bandpass', f: i % 2 ? 2100 : 2900, d: .03, v: .4, q: 6, pan: p })); tone({ f: 880, f2: 110, d: 1.4, a: .02, v: .2, pan: p, echo: 1 }); tone({ f: 220, f2: 55, d: 1.6, a: .3, v: .3, pan: p }); },
    56: (p) => { hiss({ type: 'bandpass', f: 700, f2: 5200, d: .32, a: .12, v: .42, q: 1.6, pan: p }); tone({ t: ac.currentTime + .14, type: 'triangle', f: 1900, f2: 1500, d: .5, v: .1, pan: p, echo: 1 }); tone({ f: 82, f2: 40, d: .5, v: .4, pan: p }); },
    57: (p) => { tone({ f: 40, f2: 150, d: .9, a: .5, v: .5, pan: p }); tone({ type: 'sawtooth', f: 73, f2: 36, d: 1.3, a: .2, v: .2, lp: 420, q: 5, pan: p, echo: 1 }); hiss({ type: 'bandpass', f: 1700, f2: 180, d: 1, a: .3, v: .25, q: 2, pan: p }); },
    58: (p) => { hiss({ f: 2200, f2: 350, d: .4, a: .01, v: .4, pan: p }); hiss({ t: ac.currentTime + .1, type: 'bandpass', f: 1300, f2: 600, d: .35, v: .2, pan: p }); },
    43: () => [0, 1, 2].forEach(i => tone({ t: ac.currentTime + .35 + i * .08, type: 'triangle', f: 1900 + i * 420, d: .16, v: .1, echo: 1 })),
    44: (p) => { tone({ f: 95, f2: 34, d: .42, v: .8, pan: p }); tone({ type: 'square', f: 48, d: .2, v: .2, lp: 200, pan: p }); },
    45: (p, v) => hiss({ type: 'bandpass', f: 1500, f2: 1100, d: .2, a: .05, v: .12 * v, q: .6, pan: p }),
    46: (p) => { tone({ type: 'triangle', f: 520, f2: 170, d: .1, v: .35, pan: p }); hiss({ f: 1200, d: .05, v: .2, pan: p }); },
    31: (p) => { tone({ f: 130, f2: 45, d: .18, v: .6, pan: p }); hiss({ f: 600, f2: 150, d: .14, v: .35, pan: p }); },
  };
  const GAP = { 1: .045, 2: .05, 30: .07, 4: .05, 9: .05, 6: .09, 24: .5, 31: .07, 10: .2, 22: .3, 33: .08, 34: .06, 35: .25, 36: .09, 37: .1, 38: .1, 40: .3, 44: .1, 45: .16, 46: .08, 50: .8, 51: 1, 52: 1.5, 53: .3, 54: .9, 55: 1, 56: .25, 57: .7, 58: .2 };
  function play(k, pan = 0, v = 1) {
    if (!ac || ac.state !== 'running' || !S[k] || vols.sfx === 0) return;
    const t = ac.currentTime; if (t - (last[k] || -9) < (GAP[k] || .02)) return; last[k] = t; S[k](pan, v);
  }
  // ---- music: a minor-key corrido over a dembow beat; more layers as things heat up ----
  const ROOT = [38, 38, 34, 33, 38, 41, 34, 33], LEAD = [62, , 65, 69, , 68, 69, , 74, , 72, 70, 69, , 65, 64, 62, , 65, 69, , 70, 69, 65, 64, , 61, 64, 62, , ,];
  function music() {
    if (!ac || ac.state !== 'running' || document.hidden) { if (ac) nextT = ac.currentTime + .1; return; }
    const spb = 60 / (rolling ? 92 : [88, 96, 104, 112][mood]) / 4;
    while (nextT < ac.currentTime + .2) { if (vols.mus > 0) (rolling ? groove : beat)(step, nextT, spb); step++; nextT += spb; }
  }
  function beat(i, t, d) {
    const s = i % 16, bar = Math.floor(i / 16), r = ROOT[bar % 8], o = { to: mus };
    if (s % 8 === 0 || (s === 4 || s === 12)) tone({ ...o, t, f: 130, f2: 42, d: .2, v: mood ? .7 : .4 });
    if (s === 3 || s === 6 || s === 11 || s === 14) { hiss({ ...o, t, type: 'bandpass', f: 1700, d: .11, v: mood ? .3 : .13, q: .8 }); }
    if (mood && s % 2 === 0) hiss({ ...o, t, type: 'highpass', f: 7500, d: .035, v: s % 4 === 2 ? .12 : .06 });
    else if (!mood && s % 4 === 2) hiss({ ...o, t, type: 'highpass', f: 6000, d: .05, v: .06 });
    if (s % 8 === 0) tone({ ...o, t, type: 'sawtooth', f: N(r), d: d * 3.4, v: .34, lp: 420, lp2: 160 }); // tuba-ish bass
    if (s % 8 === 6) tone({ ...o, t, type: 'sawtooth', f: N(r + (s === 6 ? 7 : 12)), d: d * 1.6, v: .26, lp: 460, lp2: 180 });
    if (s === 4 || s === 12 || (mood > 1 && s === 14)) for (const n of [12, 15, 19]) tone({ ...o, t, type: 'triangle', f: N(r + n + 12), d: .13, v: .075 }); // guitar stab
    const play = mood === 0 ? bar % 4 > 1 : bar % 2 === 0 || mood > 1, n = LEAD[(i >> 1) % 32];
    if (play && i % 2 === 0 && n) { const b = mood ? 'sawtooth' : 'triangle'; for (const det of mood ? [0, .09, 3.98] : [0]) tone({ ...o, t, type: b, f: N(n + det), d: d * 2.2, a: .02, v: mood ? .05 : .085, lp: mood ? 1900 : 2600, q: 2 }); }
    if (mood === 3) { tone({ ...o, t, type: 'square', f: N(r + (s % 4 === 0 ? 0 : s % 4 === 2 ? 12 : 1)), d: d * .8, v: .12, lp: 700 }); if (s === 8) hiss({ ...o, t, f: 3000, f2: 400, d: .25, v: .35 }); }
  }
  // ---- card packs: a laid-back cumbia groove that fills out once the pack is torn ----
  let rolling = 0, rolled = 0;
  function roll(k) { if (k && !rolling && ac) { step = 0; nextT = ac.currentTime + .05; } rolling = k; if (k === 2) rolled = step; }
  const CH = [[57, 60, 64, 67], [53, 57, 60, 64], [48, 52, 55, 59], [55, 59, 62, 65]];
  function groove(i, t, d) {
    const s = i % 16, c = CH[(i >> 4) % 4], o = { to: mus }, full = rolling > 1, k = Math.min(1, full ? .6 + (i - rolled) / 32 : .5);
    if (s % 4 === 0) tone({ ...o, t, f: 118, f2: 44, d: .2, v: full ? .75 : .32 });
    if (full && (s === 4 || s === 12)) { hiss({ ...o, t, type: 'bandpass', f: 1500, d: .14, v: .34 }); tone({ ...o, t, type: 'triangle', f: 210, f2: 140, d: .09, v: .2 }); }
    if (s % 4 !== 1) hiss({ ...o, t: t + (s % 2 ? d * .16 : 0), type: 'highpass', f: 6800, d: s % 4 === 2 ? .08 : .03, v: s % 4 === 2 ? .15 * k : .09 * k }); // guiro
    if ([0, 6, 8, 14].includes(s)) tone({ ...o, t, type: 'triangle', f: N(c[s % 8 ? 2 : 0] - 24), d: d * 2.6, v: .62, lp: 600 });
    if (s % 8 === 2 || s % 8 === 6) for (const n of c) tone({ ...o, t, type: 'sawtooth', f: N(n), d: .16, a: .01, v: .045 * (full ? 1.4 : 1), lp: full ? 2600 : 900 });
    if (full && [0, 3, 6, 8, 10, 11, 14].includes(s)) tone({ ...o, t, type: 'triangle', f: N(c[(s * 5 + (i >> 4)) % 4] + 12 + (s === 8 ? 12 : 0)), d: .28, v: .11, echo: 0 });
  }
  // ---- plastic film ----
  // Foil film makes its noise in folds: each fold gives way in a run of tiny snaps, quick at first and then slower, and rings at its own pitch.
  // Bigger panels pop lower. This adds up every snap on its own, so no two crinkles are the same.
  function film({ len, folds, snaps = 26, amt = 1, pops = .06, lo = 1700, hi = 9000, tail = .04, even = false }) {
    const R = ac.sampleRate, b = ac.createBuffer(2, (len + tail) * R | 0, R), L = b.getChannelData(0), Q = b.getChannelData(1), size = L.length, exp = m => -Math.log(1 - Math.random()) * m;
    for (let f = 0; f < folds; f++) {
      const own = lo * (hi / lo) ** (Math.random() ** 1.3), pan = Math.random(), loud = .25 + .75 * Math.random() ** 2, n = snaps * (.4 + Math.random() * 1.3) | 0; let t = (even ? (f + Math.random()) / folds : Math.random() ** 1.15) * len * .92, gap = .0009 + Math.random() * .002;
      for (let i = 0; i < n; i++) {
        t += exp(gap); gap *= 1.09; if (t > len) break;
        const pop = Math.random() < pops, fr = pop ? 420 + Math.random() * 900 : own * (.72 + Math.random() * .6), w = 6.2832 * fr / R, w2 = w * (1.47 + Math.random() * .5), dec = Math.exp(-1 / (R * (pop ? .003 + Math.random() * .006 : .0004 + Math.random() ** 3 * .0042)));
        let e = amt * loud * (Math.random() ** 4 * .95 + .025) * (pop ? 1.5 : 1) * (1 - i / n * .5); const p = Math.max(0, Math.min(1, pan + (Math.random() - .5) * .3)), l = Math.cos(p * 1.5708), r = Math.sin(p * 1.5708), s = t * R | 0, ph = Math.random() * 6;
        for (let k = 0; e > .0006 && s + k < size; k++, e *= dec) { const v = e * (Math.sin(w * k + ph) * .55 + Math.sin(w2 * k) * .28 + (Math.random() - .5) * (k < 14 ? 1.5 : .5)); L[s + k] += v * l; Q[s + k] += v * r; }
      }
    }
    return b;
  }
  // Built ahead of time, one at a time, so opening a pack never waits for a sound.
  const bank = { small: [], big: [], bed: null, rip: null }; let making = false;
  function prep() {
    if (!ac || making) return; making = true; const jobs = [];
    for (let i = 0; i < 6; i++) jobs.push(() => bank.small.push(film({ len: .16 + i * .03, folds: 3 + i % 3, snaps: 18, amt: .8, pops: .1 })));
    for (let i = 0; i < 4; i++) jobs.push(() => bank.big.push(film({ len: .5 + i * .16, folds: 17 + i * 5, snaps: 30, amt: .8, pops: .08 })));
    jobs.push(() => { bank.bed = film({ len: 1.5, folds: 210, snaps: 22, amt: .52, pops: .03, lo: 2200, hi: 9500, tail: 0, even: true }); }, () => { bank.rip = film({ len: .4, folds: 85, snaps: 26, amt: .62, pops: .07, lo: 1500 }); });
    (function next() { const j = jobs.shift(); if (!j) return; try { j(); } catch (e) { console.warn(e); } setTimeout(next, 12); })();
  }
  const on = () => ac && ac.state === 'running' && vols.sfx > 0, any = l => l[Math.random() * l.length | 0];
  function sheet(buf, v, rate = 1, pan = 0, at = 0) { if (!on() || !buf) return; const s = ac.createBufferSource(), g = ac.createGain(); s.buffer = buf; s.playbackRate.value = rate * (.93 + Math.random() * .14); g.gain.value = v * 2.5; s.connect(g); out(g, { to: pack, pan }); s.start(ac.currentTime + at); }
  // Fingers on the pack: a little squeeze, or a proper one.
  const crinkle = (len, amt = 1, pan = 0) => { if (!on()) return; prep(); if (len < .3) sheet(any(bank.small), amt, 1, pan); else { sheet(any(bank.big), amt, 1, pan); tone({ to: pack, f: 150, f2: 90, d: .12, v: .1 * amt }); } };
  // The blade in the film. It runs for as long as the hand moves and follows its speed.
  let cut = null;
  function slice(speed, where) {
    if (!on()) return; prep(); const t = ac.currentTime;
    if (!cut && speed > .02 && bank.bed) {
      const s = ac.createBufferSource(), f = ac.createBiquadFilter(), g = ac.createGain(), z = ac.createOscillator(), zf = ac.createBiquadFilter(), zg = ac.createGain(), p = ac.createStereoPanner ? ac.createStereoPanner() : ac.createGain();
      s.buffer = bank.bed; s.loop = true; f.type = 'peaking'; f.Q.value = .9; f.gain.value = 9; g.gain.value = 0; z.type = 'sawtooth'; zf.type = 'bandpass'; zf.Q.value = 1.2; zg.gain.value = 0;
      s.connect(f); f.connect(g); g.connect(p); z.connect(zf); zf.connect(zg); zg.connect(p); p.connect(pack); s.start(t, Math.random()); z.start(t); cut = { s, f, g, z, zf, zg, p };
      hiss({ to: pack, type: 'highpass', f: 3500, d: .05, v: .3 });
    }
    if (!cut) return; const k = Math.min(1, speed / 2.4), q = Math.sqrt(k);
    cut.g.gain.setTargetAtTime(q * 3.3, t, .022); cut.f.frequency.setTargetAtTime(1900 + 3600 * where + 1500 * k, t, .04); cut.s.playbackRate.setTargetAtTime(.72 + .5 * k + .16 * where, t, .05);
    cut.z.frequency.setTargetAtTime(48 + 190 * k + 50 * where, t, .03); cut.zf.frequency.setTargetAtTime(1200 + 2600 * where + 900 * k, t, .04); cut.zg.gain.setTargetAtTime(q * .24, t, .02); if (cut.p.pan) cut.p.pan.setTargetAtTime((where - .5) * 1.1, t, .03);
  }
  function sliceEnd() { if (!cut) return; const c = cut, t = ac.currentTime; cut = null; c.g.gain.setTargetAtTime(0, t, .02); c.zg.gain.setTargetAtTime(0, t, .012); c.s.stop(t + .2); c.z.stop(t + .2); }
  // The last bit lets go.
  const rip = () => { sliceEnd(); if (!on()) return; sheet(bank.rip, 1.1); sheet(any(bank.big), .7, 1.05, 0, .1); hiss({ to: pack, type: 'bandpass', f: 1900, f2: 7000, d: .16, a: .01, v: .5, q: .8 }); tone({ to: pack, f: 210, f2: 58, d: .2, v: .55 }); hiss({ to: pack, t: ac.currentTime + .05, f: 900, f2: 260, d: .3, a: .04, v: .28 }); [0, 1, 2, 3, 4, 5, 6].forEach(i => tone({ t: ac.currentTime + .07 + i * .045, type: 'triangle', f: N(74 + [0, 4, 7, 11, 14, 19, 23][i]), d: .5, v: .055, echo: 1 })); };
  // The Black Mirror: 0 opens, 1 a switch off, 2 a switch on, 3 something happens, 4 closes.
  function dark(k) {
    if (!on()) return; const t = ac.currentTime;
    if (k === 0) { tone({ t, f: 34, f2: 55, d: 2.6, a: .6, v: .8 }); for (const [n, a] of [[38, .5], [45, .6], [50, .75], [57, .9], [63, 1.1]]) for (const det of [-.06, .06]) tone({ t: t + a, type: 'sawtooth', f: N(n + det), d: 3.2, a: .9, v: .055, lp: 260, lp2: 1500, echo: 1 }); hiss({ t, type: 'bandpass', f: 240, f2: 5200, d: .55, a: .45, v: .3, q: 2.5 }); hiss({ t: t + .5, f: 500, f2: 90, d: .8, a: .02, v: .6 }); tone({ t: t + .5, type: 'triangle', f: 2489, d: 1.8, v: .05, echo: 1 }); }
    else if (k < 3) { const f = k === 2 ? 220 : 165; tone({ t, f, f2: f * (k === 2 ? 1.5 : .7), d: .5, a: .01, v: .22, echo: 1 }); tone({ t, type: 'triangle', f: f * 8, d: k === 2 ? .6 : .15, v: .05, echo: 1 }); hiss({ t, type: 'bandpass', f: 2600, d: .02, v: .3, q: 3 }); }
    else if (k === 3) { tone({ t, f: 70, f2: 28, d: 1.4, v: .9 }); hiss({ t, type: 'bandpass', f: 3600, f2: 200, d: .9, v: .35, q: 1.5, echo: 1 }); }
    else { hiss({ t, type: 'bandpass', f: 3800, f2: 200, d: .4, a: .02, v: .3, q: 2 }); tone({ t: t + .3, f: 80, f2: 34, d: .4, v: .7 }); }
  }
  const thud = () => { if (!on()) return; tone({ to: pack, f: 125, f2: 46, d: .17, v: .55 }); hiss({ to: pack, f: 900, f2: 200, d: .09, v: .25 }); };
  // Cards sliding up along the inside of the foil: a long soft breath, with card on card in it.
  const slide = () => { if (!on()) return; const t = ac.currentTime; hiss({ to: pack, t, type: 'bandpass', f: 1100, f2: 3400, d: .75, a: .35, v: .34, q: .8 }); hiss({ to: pack, t: t + .1, type: 'highpass', f: 4800, d: .6, a: .3, v: .07 }); [0, .13, .26].forEach((a, i) => hiss({ to: pack, t: t + .62 + a, type: 'bandpass', f: 1900 + i * 260, f2: 2700 + i * 300, d: .09, a: .03, v: .22, q: 1.2 })); [0, 4, 7, 11, 14].forEach((n, i) => tone({ t: t + .15 + i * .15, type: 'sine', f: N(62 + n), d: .9, a: .2, v: .07, echo: 1 })); };
  const spin = () => { if (!on()) return; hiss({ to: pack, type: 'bandpass', f: 420, f2: 1300, d: .4, a: .22, v: .3, q: .9 }); };
  // Moving over the closed pack plays it: small glass bells, always in tune with the music, higher as `u` goes up.
  const GLASS = [81, 84, 86, 88, 91, 93, 96, 98, 100, 103, 105, 108]; let bell = -1;
  function twinkle(u, pan = 0) {
    if (!on()) return; let i = Math.round(u * (GLASS.length - 1) + (Math.random() - .5) * 2.4); i = Math.max(0, Math.min(GLASS.length - 1, i)); if (i === bell) i = i ? i - 1 : 1; bell = i; const f = N(GLASS[i]), t = ac.currentTime, v = .085 + Math.random() * .05, p = pan * .7;
    tone({ to: pack, t, f, d: 1.1, v, pan: p, echo: 1 }); tone({ to: pack, t, f: f * 2.756, d: .34, v: v * .34, pan: p }); if (f < 3300) tone({ to: pack, t, f: f * 5.404, d: .11, v: v * .16, pan: p }); tone({ to: pack, t: t + .004, f: f * 1.003, d: .9, v: v * .5, pan: -p, echo: 1 });
    if (Math.random() < .3) tone({ to: pack, t: t + .07, f: N(GLASS[Math.min(11, i + 2)] + 12), d: .5, v: v * .35, pan: -p, echo: 1 });
  }
  // One card dealt: air, then card on card.
  const deal = i => { if (!on()) return; const t = ac.currentTime, p = (i - 1) * .55; hiss({ to: pack, type: 'bandpass', f: 2200 + i * 350, f2: 4600, d: .11, a: .04, v: .55, q: 1, pan: p }); hiss({ to: pack, t: t + .17, type: 'bandpass', f: 1500 + i * 160, d: .035, v: .5, q: 1.4, pan: p }); tone({ to: pack, t: t + .17, f: 250 + i * 45, f2: 130, d: .05, v: .5, pan: p }); };
  const HIT = [[0, 7], [0, 7], [0, 4, 7], [0, 4, 7, 12], [0, 4, 7, 11, 14, 19], [0, 4, 7, 12, 16, 19, 24, 28], [0, 3, 7, 10, 14, 17, 22, 26, 31], [0, 1, 7, 8, 13, 19, 20, 25, 31, 32]];
  function flip(tier) {
    if (!on()) return; const t = ac.currentTime + .24; hiss({ to: pack, type: 'bandpass', f: 1300, f2: 4200, d: .15, a: .04, v: .3 }); hiss({ to: pack, t: t - .03, type: 'bandpass', f: 1700, d: .03, v: .4, q: 1.3 });
    HIT[tier].forEach((x, i) => tone({ t: t + i * [.06, .06, .06, .06, .07, .08, .08, .1][tier], type: 'triangle', f: N(69 + x), d: .3 + tier * .18, v: .26 - tier * .013, echo: tier > 1 }));
    if (tier > 3) for (const x of tier > 6 ? [33, 40, 45, 46, 52] : [45, 52, 57, 61]) tone({ t, type: 'sawtooth', f: N(x), d: [0, 0, 0, 0, 1.1, 2, 2.6, 4][tier], a: .03, v: .12, lp: 700, lp2: [0, 0, 0, 0, 1800, 3600, 4600, 6000][tier], echo: 1 });
    if (tier > 4) { tone({ t, f: 90, f2: 30, d: .9, v: .5 }); hiss({ t, type: 'highpass', f: 5000, d: 1.6, a: .01, v: .11, echo: 1 }); for (let i = 0; i < 8 + tier * 3; i++) tone({ t: t + .5 + i * .07, f: 1800 + Math.random() * 2600, d: .2, v: .05, echo: 1 }); }
    if (tier > 6) { tone({ t, f: 58, f2: 24, d: 2.6, v: .5 }); for (const [x, d] of [[57, 0], [64, .3], [69, .6], [76, .9], [81, 1.2]]) for (const det of [-.07, .07]) tone({ t: t + d, type: 'triangle', f: N(x + det), d: 3, a: .5, v: .1, echo: 1 }); hiss({ t: t + .1, type: 'bandpass', f: 300, f2: 2600, d: 2.6, a: 1.2, v: .22, q: 1.4 }); }
  }
  // ---- voice ----
  const clips = {};
  async function say(id, done) {
    hush(); const tok = speaking = { id }; duck();
    const finish = () => { if (speaking === tok) { speaking = null; duck(); done && done(); } };
    tok.fake = performance.now() + 60 * (tok.len || 60);
    try {
      if (!ac || vols.voice === 0) throw 0;
      const c = clips[id] || (clips[id] = await fetch(`voice/${id}.mp3`).then(r => { if (!r.ok) throw 0; return r.arrayBuffer(); }).then(b => ac.decodeAudioData(b)));
      if (speaking !== tok) return;
      const s = ac.createBufferSource(); s.buffer = c; s.connect(an); s.onended = finish; s.start(); tok.src = s;
    } catch { delete clips[id]; tok.silent = true; setTimeout(finish, 3800); }
  }
  function hush() { const s = speaking; speaking = null; if (s && s.src) { s.src.onended = null; try { s.src.stop(); } catch {} } duck(); }
  function talk() { // 0..1 mouth opening
    if (!speaking) return fake *= .8;
    if (speaking.silent || !speaking.src) { const t = performance.now() / 1000; return fake = Math.max(0, Math.sin(t * 17) * .5 + Math.sin(t * 7.3) * .4) * .8; }
    an.getFloatTimeDomainData(data); let e = 0; for (const x of data) e += x * x;
    return fake += (Math.min(1, Math.sqrt(e / 512) * 7) - fake) * .45;
  }
  return { start, play, roll, prep, crinkle, slice, sliceEnd, rip, thud, slide, spin, twinkle, deal, flip, dark, say, hush, talk, get speaking() { return !!speaking; }, mood: m => { mood = m; }, vols, apply, suspend: s => ac && (s ? ac.suspend() : ac.resume()) };
})();
