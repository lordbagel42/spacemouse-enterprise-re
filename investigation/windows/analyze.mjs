// analyze.mjs — decode 3DxWare WAMP frames for the FINDINGS writeup.
// Usage: node analyze.mjs <mode> <file.jsonl>
//   modes: seq   -> decode frames to compact "dir TYPE verb value" lines
//          affine-> list every view.affine update with t, translation, and dt/Hz
//          reads -> list the self:read requests (driver polling) in order
//          bracket-> show motion/transaction/first+last affine skeleton of a gesture
import { readFileSync } from "node:fs";

const [, , mode, file] = process.argv;
const lines = readFileSync(file, "utf8").trim().split("\n");
const frames = lines.map((l) => { try { return JSON.parse(l); } catch { return null; } }).filter(Boolean);

// WAMP v1 message type names
const T = { 0: "WELCOME", 1: "PREFIX", 2: "CALL", 3: "RESULT", 4: "ERROR", 5: "SUB", 6: "UNSUB", 7: "PUB", 8: "EVENT" };

// Decode one frame to {t,dir,type,verb,prop,val,raw}
function decode(o) {
  let p; try { p = JSON.parse(o.payload); } catch { return { ...o, type: "?", raw: o.payload }; }
  const type = T[p[0]] ?? p[0];
  let verb = "", prop = "", val = "";
  if (p[0] === 2) { // CALL [2, callId, procURI, ...args]
    verb = p[2];
    if (verb === "3dx_rpc:update") { prop = "focus/cmd"; val = JSON.stringify(p[4]); }
    else { prop = p[3] ?? ""; val = JSON.stringify(p.slice(4)); }
  } else if (p[0] === 8) { // EVENT [8, topic, [2, callId, "self:read|update", "", prop, val]]
    const e = p[2];
    if (Array.isArray(e)) { verb = e[2]; prop = e[4] ?? ""; val = JSON.stringify(e[5]); }
    else { val = JSON.stringify(e); }
  } else if (p[0] === 3) { verb = "result"; val = JSON.stringify(p[2]); }
  else if (p[0] === 4) { verb = "error"; val = JSON.stringify(p.slice(2)); }
  return { t: o.t, dir: o.dir, type, verb, prop, val };
}

const dec = frames.map(decode);

function num(s) { return typeof s === "number" ? s : parseFloat(s); }

if (mode === "seq") {
  const n = parseInt(process.argv[4] || "60");
  dec.slice(0, n).forEach((d) => {
    let v = d.val || "";
    if (v.length > 90) v = v.slice(0, 90) + "…";
    console.log(`${d.t.toFixed(3)} ${d.dir.padEnd(4)} ${String(d.type).padEnd(7)} ${(d.verb || "").padEnd(14)} ${(d.prop || "").padEnd(20)} ${v}`);
  });
}

if (mode === "affine") {
  const aff = dec.filter((d) => d.prop === "view.affine" && d.verb === "self:update");
  let prev = null;
  const dts = [];
  aff.forEach((d, i) => {
    const m = JSON.parse(d.val)[0]; // val = "[[16 numbers]]" for update arg array
    const arr = Array.isArray(m) ? m : JSON.parse(d.val);
    const tr = [arr[12], arr[13], arr[14]];
    let dt = "";
    if (prev !== null) { dt = (d.t - prev) * 1000; dts.push(dt); }
    prev = d.t;
    if (i < 8 || i >= aff.length - 3)
      console.log(`${d.t.toFixed(4)} dt=${dt === "" ? "-" : dt.toFixed(1) + "ms"} tr=[${tr.map((x) => x.toFixed(5)).join(", ")}]`);
  });
  dts.sort((a, b) => a - b);
  const med = dts[Math.floor(dts.length / 2)];
  const mean = dts.reduce((a, b) => a + b, 0) / dts.length;
  console.log(`\n#updates=${aff.length}  median dt=${med?.toFixed(2)}ms (${(1000 / med).toFixed(1)} Hz)  mean=${mean.toFixed(2)}ms (${(1000 / mean).toFixed(1)} Hz)`);
}

if (mode === "reads") {
  const rd = dec.filter((d) => d.verb === "self:read");
  const counts = {};
  rd.forEach((d) => (counts[d.prop] = (counts[d.prop] || 0) + 1));
  console.log("self:read properties (count):");
  Object.entries(counts).sort((a, b) => b[1] - a[1]).forEach(([k, v]) => console.log(`  ${String(v).padStart(4)}  ${k}`));
  console.log("\nfirst 20 reads in order:");
  rd.slice(0, 20).forEach((d) => console.log(`  ${d.t.toFixed(3)}  ${d.prop}`));
}

if (mode === "bracket") {
  // show motion, transaction, pivot, hit, and affine-run boundaries
  let lastAffine = 0;
  dec.forEach((d) => {
    const isAffine = d.prop === "view.affine" && d.verb === "self:update";
    if (isAffine) { lastAffine++; return; }
    if (lastAffine) { console.log(`        … ${lastAffine} × view.affine update …`); lastAffine = 0; }
    if (/motion|transaction|pivot|hit|view\.target|coordinateSystem|view\.perspective|model\.extents|view\.extents/.test(d.prop) || d.prop === "focus/cmd") {
      let v = d.val || ""; if (v.length > 70) v = v.slice(0, 70) + "…";
      console.log(`${d.t.toFixed(3)} ${d.dir.padEnd(4)} ${String(d.type).padEnd(6)} ${(d.verb || "").padEnd(12)} ${(d.prop || "").padEnd(18)} ${v}`);
    }
  });
  if (lastAffine) console.log(`        … ${lastAffine} × view.affine update …`);
}
