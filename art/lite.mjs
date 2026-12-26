// Makes the light copies of web/packs that the Ultra low graphics setting loads: only the far model of each thing, thinned out a little more.
//   npm install --no-save meshoptimizer && node art/lite.mjs      run it after build.py packs
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';
import { MeshoptSimplifier as S } from 'meshoptimizer';

await S.ready;
const dir = path.join(path.dirname(fileURLToPath(import.meta.url)), '../web/packs'), SIZE = 24;

function read(key) {
  const text = fs.readFileSync(path.join(dir, key + '.js'), 'utf8'), raw = zlib.inflateRawSync(Buffer.from(text.slice(text.indexOf('="') + 2, text.lastIndexOf('"')), 'base64'));
  const [hl, vl, il] = [0, 4, 8].map(o => raw.readUInt32LE(o)), head = JSON.parse(raw.subarray(12, 12 + hl)), n = vl / SIZE, vb = Buffer.alloc(vl);
  for (let k = 0, p = 12 + hl; k < SIZE; k++) for (let i = 0, a = 0; i < n; i++) vb[i * SIZE + k] = a = a + raw[p++] & 255;
  return { head, vb, ib: new Uint16Array(new Uint8Array(raw.subarray(12 + hl + vl, 12 + hl + vl + il)).buffer) };
}
// How many triangles a model keeps. Small ones are left alone; the big ones with no far model of their own (Tío Skeeter) lose the most.
const goal = (t, far, skin) => t < 170 ? t : far ? Math.max(170, t * (skin ? .4 : .5)) : t < 1500 ? Math.max(300, t * .5) : Math.max(700, t * .28);

function write(key, { head, vb, ib }) {
  const V = [], I = []; let nv = 0, ni = 0, was = 0; const meshes = {};
  for (const name in head.meshes) {
    const m = head.meshes[name], [vs, vc, is, ic, half] = m.lo || m.hi; let ix = new Uint32Array(ib.subarray(is, is + ic)); was += ic / 3;
    const want = Math.round(goal(ic / 3, !!m.lo, m.skin)) * 3;
    if (want < ic) {
      const pos = new Float32Array(vc * 3), at = new Float32Array(vc * 6);
      for (let i = 0; i < vc; i++) { const o = (vs + i) * SIZE; for (let k = 0; k < 3; k++) { pos[i * 3 + k] = vb.readInt16LE(o + k * 2) / 32767; at[i * 6 + k] = vb.readInt8(o + 8 + k) / 127; at[i * 6 + 3 + k] = vb[o + 12 + k] / 255; } }
      ix = S.simplifyWithAttributes(ix, pos, 3, at, 6, [.25, .25, .25, .6, .6, .6], null, want, .06, [])[0];
    }
    const seen = new Map(), out = []; for (const i of ix) { if (!seen.has(i)) { seen.set(i, seen.size); V.push(vb.subarray((vs + i) * SIZE, (vs + i + 1) * SIZE)); } out.push(seen.get(i)); }
    // Leaves are drawn with holes in them, which costs more, so the page wants to know who has any.
    const leaf = [...seen.keys()].some(i => (vb.readUInt16LE((vs + i) * SIZE + 6) & 63) === 41);
    meshes[name] = { skin: m.skin, ...(leaf ? { leaf: 1 } : {}), hi: [nv, seen.size, ni, out.length, half] }; nv += seen.size; ni += out.length; I.push(...out);
  }
  let h = Buffer.from(JSON.stringify({ ...head, meshes })); h = Buffer.concat([h, Buffer.alloc(-h.length & 3, 32)]);
  const v = Buffer.concat(V), pl = Buffer.alloc(v.length); for (let k = 0, p = 0; k < SIZE; k++) for (let i = 0, a = 0; i < nv; i++) { const b = v[i * SIZE + k]; pl[p++] = b - a & 255; a = b; }
  if (I.length & 1) I.push(0); const l = Buffer.alloc(12); [h.length, v.length, I.length * 2].forEach((x, i) => l.writeUInt32LE(x, i * 4));
  const z = zlib.deflateRawSync(Buffer.concat([l, h, pl, Buffer.from(new Uint16Array(I).buffer)]), { level: 9 }), file = path.join(dir, `lite-${key}.js`);
  fs.writeFileSync(file, `// Made by art/lite.mjs from ${key}.js.\n(window.PACKS=window.PACKS||{})["lite-${key}"]="${z.toString('base64')}";\n`);
  console.log(`lite-${key}: ${was} to ${ni / 3 | 0} triangles, ${nv} vertices, ${fs.statSync(file).size >> 10} KB`);
}
for (const f of fs.readdirSync(dir)) if (/^(core|map\d+)\.js$/.test(f)) write(f.slice(0, -3), read(f.slice(0, -3)));
