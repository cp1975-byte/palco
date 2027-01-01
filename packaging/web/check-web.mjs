// Uses the web version like somebody with a phone: language, typing, files, a track, the
// metronome, a copy of the library, no internet, a second tab.
//   node packaging/web/check-web.mjs <webkit|chromium> <address> [folder for pictures]
// Needs Playwright (npm install playwright; npx playwright install webkit).
import * as playwright from "playwright";
import fs from "fs";

const [engine, site, shots = "shots"] = process.argv.slice(2);
fs.mkdirSync(shots, { recursive: true });

// what is picked: a song, a sheet and a track
const song = { name: "a.cho", mimeType: "text/plain", buffer: Buffer.from("Vinda de Ficheiro\nBanda\n\n[C]La la [G]la\n") };
const draw = "2 w 60 700 m 540 700 l S 60 500 m 540 500 l S";
const objects = ["<</Type/Catalog/Pages 2 0 R>>", "<</Type/Pages/Kids[3 0 R]/Count 1>>", "<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Contents 4 0 R>>", `<</Length ${draw.length}>>stream\n${draw}\nendstream`];
let pdf = "%PDF-1.4\n";
const at = objects.map((o, i) => { const p = pdf.length; pdf += `${i + 1} 0 obj${o}endobj\n`; return p; });
pdf += `xref\n0 5\n0000000000 65535 f \n${at.map((p) => String(p).padStart(10, "0") + " 00000 n \n").join("")}trailer<</Size 5/Root 1 0 R>>\nstartxref\n${pdf.length}\n%%EOF`;
const sheet = { name: "b.pdf", mimeType: "application/pdf", buffer: Buffer.from(pdf) };
const wav = Buffer.alloc(44 + 44100 * 2 * 15);
wav.write("RIFF", 0); wav.writeUInt32LE(wav.length - 8, 4); wav.write("WAVEfmt ", 8); wav.writeUInt32LE(16, 16); wav.writeUInt16LE(1, 20); wav.writeUInt16LE(1, 22);
wav.writeUInt32LE(44100, 24); wav.writeUInt32LE(88200, 28); wav.writeUInt16LE(2, 32); wav.writeUInt16LE(16, 34); wav.write("data", 36); wav.writeUInt32LE(wav.length - 44, 40);
for (let i = 0; i < 44100 * 15; i++) wav.writeInt16LE(Math.round(9000 * Math.sin((i * 440 * 2 * Math.PI) / 44100)), 44 + i * 2);
const track = { name: "t.wav", mimeType: "audio/wav", buffer: wav };

const browser = await playwright[engine].launch(engine === "chromium" ? { args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"], ...(process.env.CHROME ? { executablePath: process.env.CHROME } : {}) } : {});
const context = await browser.newContext({ viewport: { width: 402, height: 780 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true, locale: "pt-PT", acceptDownloads: true });
await context.addInitScript(() => {
  // Chrome pretending to be a phone gives this size wrong; Safari does not have it
  if (window.ResizeObserverEntry) delete ResizeObserverEntry.prototype.devicePixelContentBoxSize;
  const observe = ResizeObserver.prototype.observe;
  ResizeObserver.prototype.observe = function (e, o) { if (o?.box === "device-pixel-content-box") throw new TypeError("no"); return observe.call(this, e, o); };
  // a download can be checked, the share screen cannot
  Object.defineProperty(navigator, "canShare", { value: undefined });
  // pieces of sound that are not silence
  window.loud = 0;
  const start = AudioBufferSourceNode.prototype.start;
  AudioBufferSourceNode.prototype.start = function (...a) { if (this.context.state === "running" && this.buffer.getChannelData(0).some((v) => Math.abs(v) > 0.01)) window.loud++; return start.apply(this, a); };
});

let page, bad = 0;
const check = (name, ok) => { console.log(ok ? "ok  " : "FAIL", name); if (!ok) bad++; };
async function open(query) {
  if (page) await page.close();
  page = await context.newPage();
  page.on("console", (m) => { if (!/GL Driver|Autofocus/.test(m.text())) { if (m.type() === "error") bad++; console.log("page:", m.type(), m.text().slice(0, 700)); } });
  page.on("pageerror", (e) => { bad++; console.log("page error:", String(e).slice(0, 700)); });
  await page.goto(site + query);
  await page.waitForFunction(() => document.getElementById("wait").hidden, null, { timeout: 60000 });
  await page.waitForTimeout(1500);
}
const shot = (name) => page.screenshot({ path: `${shots}/${engine}-${name}.png` });
const tap = async (x, y) => { await page.touchscreen.tap(x, y); await page.waitForTimeout(700); };
// (Playwright has no wheel in its phone Safari)
async function scroll(by) {
  for (const [kind, name, more] of [["MouseEvent", "mousemove", {}], ["WheelEvent", "wheel", { deltaY: by }]]) {
    await page.evaluate(([kind, name, more]) => document.querySelector("canvas").dispatchEvent(new window[kind](name, { clientX: 200, clientY: 500, bubbles: true, cancelable: true, ...more })), [kind, name, more]);
    await page.waitForTimeout(900);
  }
}
const files = () => page.evaluate(() => new Promise((ok) => {
  const r = indexedDB.open("palco");
  r.onsuccess = () => {
    const s = r.result.transaction("files").objectStore("files"), k = s.getAllKeys(), v = s.getAll();
    v.onsuccess = () => { r.result.close(); ok(k.result.map((name, i) => [name, name.endsWith("library.json") ? new TextDecoder().decode(v.result[i].bytes) : ""])); };
  };
}));
const library = async () => JSON.parse((await files()).find((f) => f[0].endsWith("library.json"))[1]);
async function pick(x, y, chosen) {
  const chooser = page.waitForEvent("filechooser", { timeout: 6000 }).catch(() => null);
  await tap(x, y);
  const c = await chooser;
  check("the file screen opens", !!c);
  if (c) await c.setFiles(chosen);
  await page.waitForTimeout(3500);
}

await open("?try"); await shot("language");
await tap(201, 433); await tap(201, 477); await shot("song");
check("language kept", (await library()).settings.language === 1);
await page.evaluate(() => navigator.serviceWorker.ready);

await open("?try&open=songs"); await tap(201, 147); await page.keyboard.insertText("nascer"); await page.waitForTimeout(700); await shot("typed");

await open("?try&open=playback"); await scroll(350); await shot("track-button");
await pick(106, 685, [track]);
await open("?try"); await tap(34, 662); await page.waitForTimeout(4000); await shot("track");
check("the track sounds", (await page.evaluate(() => window.loud)) > 20);

await open("?try&open=import"); await pick(200, 250, [song, sheet]); await shot("picked");
check("song file", (await library()).songs.some((s) => s.text.startsWith("Vinda de Ficheiro")));
check("sheet kept", (await files()).some((f) => /anexos\/.*pdf/.test(f[0])));

await open("?try&open=playback"); await tap(216, 229); await page.waitForTimeout(3500); await shot("metronome");
check("the metronome sounds", (await page.evaluate(() => window.loud)) > 2);

await open("?try&open=sync"); await shot("copy");
const download = page.waitForEvent("download", { timeout: 8000 }).catch(() => null);
await tap(120, 244);
check("a copy of the library", !!(await download));

const songs = (await library()).songs.length;
await context.setOffline(true);
try { await open("?try"); check("opens without internet, songs there", (await library()).songs.length === songs && songs >= 6); await shot("offline"); } catch (e) { check("opens without internet " + String(e).slice(0, 200), false); }
await context.setOffline(false);

await open("?try");
for (const s of ["sets", "style", "editor", "calendar", "tuner"]) { await open("?try&open=" + s); await shot(s); }

const second = await context.newPage();
await second.goto(site + "?try"); await second.waitForTimeout(7000);
check("a second tab is refused", await second.evaluate(() => !document.getElementById("note").hidden));
await browser.close();

console.log("problems:", bad);
process.exit(bad ? 1 : 0);
