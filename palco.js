// What the web version of Palco asks of the browser. Called from src/web.rs.

const text = {
  en: {
    install: "Put Palco on this device",
    steps: ["Tap <b>Share</b> (the square with an arrow; on some iPhones it is inside <b>•••</b>)", "Choose <b>Add to Home Screen</b>", "Open Palco from its icon. From then on it works without internet"],
    why: "Songs added here, in Safari, do not go to the icon: install first.",
    try: "Just try it, without installing",
    twice: "Palco is already open in another tab or window. Use that one, or close it and reload this page.",
    stopped: "Palco stopped. Your songs are saved.",
    full: "The browser has no more room for the songs. Save a copy in More ▸ Library and delete what you do not need.",
    failed: "Palco could not start in this browser. On an iPhone it needs iOS 16 or newer.",
    reload: "Open again",
  },
  pt: {
    install: "Pôr o Palco neste aparelho",
    steps: ["Toque em <b>Partilhar</b> (o quadrado com uma seta; em alguns iPhones está dentro de <b>•••</b>)", "Escolha <b>Adicionar ao ecrã principal</b>", "Abra o Palco pelo ícone. A partir daí funciona sem internet"],
    why: "As músicas que juntar aqui, no Safari, não passam para o ícone: instale primeiro.",
    try: "Só experimentar, sem instalar",
    twice: "O Palco já está aberto noutro separador ou janela. Use esse, ou feche-o e recarregue esta página.",
    stopped: "O Palco parou. As suas músicas estão guardadas.",
    full: "O browser não tem mais espaço para as músicas. Guarde uma cópia em Mais ▸ Biblioteca e apague o que não precisa.",
    failed: "O Palco não conseguiu abrir neste browser. Num iPhone precisa do iOS 16 ou mais recente.",
    reload: "Abrir outra vez",
  },
  fr: {
    install: "Mettre Palco sur cet appareil",
    steps: ["Touchez <b>Partager</b> (le carré avec une flèche ; sur certains iPhone, dans <b>•••</b>)", "Choisissez <b>Sur l'écran d'accueil</b>", "Ouvrez Palco par son icône. Ensuite, il marche sans internet"],
    why: "Les chansons ajoutées ici, dans Safari, ne passent pas dans l'icône : installez d'abord.",
    try: "Juste essayer, sans installer",
    twice: "Palco est déjà ouvert dans un autre onglet ou une autre fenêtre. Utilisez-le, ou fermez-le et rechargez cette page.",
    stopped: "Palco s'est arrêté. Vos chansons sont enregistrées.",
    full: "Le navigateur n'a plus de place pour les chansons. Enregistrez une copie dans Plus ▸ Bibliothèque et supprimez ce qui ne sert pas.",
    failed: "Palco n'a pas pu s'ouvrir dans ce navigateur. Sur un iPhone, il faut iOS 16 ou plus récent.",
    reload: "Rouvrir",
  },
  es: {
    install: "Poner Palco en este dispositivo",
    steps: ["Toque <b>Compartir</b> (el cuadrado con una flecha; en algunos iPhone está dentro de <b>•••</b>)", "Elija <b>Añadir a pantalla de inicio</b>", "Abra Palco desde el icono. A partir de ahí funciona sin internet"],
    why: "Las canciones que añada aquí, en Safari, no pasan al icono: instale primero.",
    try: "Solo probar, sin instalar",
    twice: "Palco ya está abierto en otra pestaña o ventana. Use esa, o ciérrela y recargue esta página.",
    stopped: "Palco se ha detenido. Sus canciones están guardadas.",
    full: "El navegador no tiene más espacio para las canciones. Guarde una copia en Más ▸ Biblioteca y borre lo que no necesite.",
    failed: "Palco no ha podido abrirse en este navegador. En un iPhone necesita iOS 16 o posterior.",
    reload: "Abrir otra vez",
  },
};
const t = text[(navigator.language || "en").slice(0, 2).toLowerCase()] || text.en;
const $ = (id) => document.getElementById(id);
const apple = /iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
const installed = navigator.standalone === true || matchMedia("(display-mode: standalone)").matches;

function say(html, button) {
  $("note").innerHTML = html + (button ? `<button>${button}</button>` : "");
  $("note").hidden = false;
  return new Promise((done) => $("note").querySelector("button")?.addEventListener("click", () => { $("note").hidden = true; done(); }));
}

// ---------------------------------------------------- sound
// An iPhone only lets sound start inside a tap, and Palco answers a tap one frame later.
// So each tap leaves one sound output ready, asleep, and Palco is given that one.
const Sound = window.AudioContext;
const sounding = new Set();
let spare = null;
// "playback": heard even with the silent switch on. Until then, music from other apps goes on.
const session = (type) => { try { if (navigator.audioSession) navigator.audioSession.type = type; } catch {} };
function soundTap() {
  for (const c of sounding) if (c.state !== "running" && c.state !== "closed") c.resume().catch(() => {});
  if (spare || !Sound) return;
  if (!sounding.size) session("ambient");
  const c = spare = new Sound({ sampleRate: 44100 });
  c.resume().then(() => { if (spare === c) c.suspend(); }).catch(() => {});
}
if (Sound) {
  window.AudioContext = function (options) {
    const c = spare || new Sound(options);
    spare = null;
    session("playback");
    sounding.add(c);
    c.addEventListener("statechange", () => { if (c.state === "closed") { sounding.delete(c); if (!sounding.size) session("ambient"); } });
    return c;
  };
  for (const e of ["touchend", "click", "keydown"]) addEventListener(e, soundTap, { capture: true, passive: true });
}

// ---------------------------------------------------- the files, in IndexedDB

let db, app, batch = [];

function open_db() {
  return new Promise((ok, no) => {
    const r = indexedDB.open("palco", 1);
    r.onupgradeneeded = () => r.result.createObjectStore("files");
    r.onsuccess = () => ok(r.result);
    r.onerror = () => no(r.error);
  });
}

function each_file(f) {
  return new Promise((ok, no) => {
    const r = db.transaction("files").objectStore("files").openCursor();
    r.onerror = () => no(r.error);
    r.onsuccess = () => {
      const c = r.result;
      if (!c) return ok();
      f(c.key, c.value.bytes, c.value.at);
      c.continue();
    };
  });
}

let told_full = false;

// ---------------------------------------------------- called by the app

let worker = null, looked = Date.now();
globalThis.palco = {
  ready() { $("wait").hidden = true; },

  // a newer version is kept and ready; to use it, this one has to go first
  fresh: () => !!(worker?.waiting && navigator.serviceWorker.controller),
  renew() {
    navigator.serviceWorker.addEventListener("controllerchange", () => location.reload());
    // (the songs are written every half second)
    setTimeout(() => worker.waiting?.postMessage("now"), 1500);
  },

  // everything that changed together is written together, or not at all
  keep(path, bytes, at) { batch.push([path, at ? { bytes: bytes.slice(), at } : null]); },
  kept() {
    const all = batch;
    batch = [];
    const write = (again) => {
      const tr = db.transaction("files", "readwrite");
      const s = tr.objectStore("files");
      for (const [path, file] of all) file ? s.put(file, path) : s.delete(path);
      tr.onabort = tr.onerror = (e) => {
        e.preventDefault?.();
        if (tr.error?.name === "QuotaExceededError") {
          if (!told_full) { told_full = true; say(t.full, "OK"); }
        } else if (again) {
          // Safari sometimes closes the database while the app is away
          open_db().then((d) => { db = d; write(false); });
        }
      };
    };
    try { write(true); } catch { open_db().then((d) => { db = d; write(false); }); }
  },

  pick(token, kinds, many) {
    const i = document.createElement("input");
    i.type = "file";
    i.multiple = many;
    // chord files have endings that the system does not know: then everything is shown
    if (kinds.split(",").every((k) => /^(image|audio)\/|pdf$/.test(k))) i.accept = kinds;
    i.style.display = "none";
    document.body.append(i);
    i.onchange = async () => {
      const paths = [];
      for (const f of i.files) paths.push(app.palco_received(f.name, new Uint8Array(await f.arrayBuffer())));
      i.remove();
      app.palco_picked(token, paths.join("\n"));
    };
    i.oncancel = () => { i.remove(); app.palco_picked(token, ""); };
    i.click();
  },

  async give(token, bytes, name, mime) {
    const file = new File([bytes.slice()], name, { type: mime });
    const done = (ok) => { if (token) app.palco_saved(token, ok); };
    if (apple || navigator.maxTouchPoints > 0) {
      // the system's screen: save to Files, AirDrop, print, send
      const data = { files: [file] };
      if (navigator.canShare?.(data)) {
        try { await navigator.share(data); return done(true); } catch (e) { if (e.name === "AbortError") return done(false); }
      }
    }
    const a = document.createElement("a");
    a.href = URL.createObjectURL(file);
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 60000);
    done(true);
  },

  share(title, text) {
    if (navigator.share) navigator.share({ title, text }).catch(() => {});
    else navigator.clipboard?.writeText(text);
  },

  paste() { navigator.clipboard?.readText().then((s) => { if (s) app.palco_pasted(s); }).catch(() => {}); },
  touch() { return matchMedia("(pointer: coarse)").matches && !!navigator.clipboard?.readText; },

  awake(on) { lit = on; light(); },

  // the notch, the home line and the keyboard, in real pixels
  insets() {
    const s = getComputedStyle($("edges")), v = visualViewport, d = devicePixelRatio;
    const keyboard = v && v.scale < 1.05 ? Math.max(0, innerHeight - v.height) : 0;
    const px = (k) => parseFloat(s[k]) || 0;
    return new Float32Array([px("paddingLeft") * d, px("paddingTop") * d, px("paddingRight") * d, Math.max(px("paddingBottom"), keyboard > 60 ? keyboard : 0) * d]);
  },
};

let lit = false, lamp = null;
async function light() {
  if (!lit) { lamp?.release(); lamp = null; return; }
  if (lamp && !lamp.released) return;
  try { lamp = await navigator.wakeLock?.request("screen"); } catch { /* asked again with the next touch */ }
}

// ---------------------------------------------------- start

async function start() {
  const q = new URLSearchParams(location.search);
  if ("serviceWorker" in navigator) navigator.serviceWorker.register("sw.js").then((r) => {
    worker = r;
    r.addEventListener("updatefound", () => r.installing?.addEventListener("statechange", () => app?.palco_wake()));
  }).catch(() => {});
  if (apple && !installed && !q.has("try")) {
    $("wait").hidden = true;
    await say(`<h1>${t.install}</h1><ol>${t.steps.map((s) => `<li>${s}</li>`).join("")}</ol><p>${t.why}</p>`, t.try);
    $("wait").hidden = false;
  }
  // two at once would write over each other
  if (navigator.locks) {
    const ask = () => new Promise((ok) => navigator.locks.request("palco", { ifAvailable: true }, (l) => { ok(!!l); return l ? new Promise(() => {}) : undefined; }));
    let mine = await ask();
    // one that was just closed takes a moment to go
    for (let i = 0; i < 8 && !mine; i++) { await new Promise((ok) => setTimeout(ok, 400)); mine = await ask(); }
    if (!mine) { $("wait").hidden = true; await say(t.twice, t.reload); return location.reload(); }
  }
  navigator.storage?.persist?.();
  app = await import("./pkg/palco.js");
  await app.default();
  db = await open_db();
  await each_file((path, bytes, at) => app.palco_file(path, bytes, at));
  await app.palco_start($("canvas"), q.get("open") ?? undefined);
  $("canvas").focus();

  const flush = () => app.palco_flush();
  const timer = setInterval(() => {
    const why = app.palco_stopped();
    if (why === undefined) return flush();
    clearInterval(timer);
    console.error(why);
    say(`<p>${t.stopped}</p><small></small>`, t.reload).then(() => location.reload());
    $("note").querySelector("small").textContent = why;
  }, 500);
  addEventListener("pagehide", flush);
  document.addEventListener("visibilitychange", () => { 
    if (document.hidden) return flush();
    light();
    // an app on the Home Screen can stay open for weeks
    if (worker && Date.now() - looked > 6 * 3600e3) { looked = Date.now(); worker.update().catch(() => {}); }
  });
  document.addEventListener("pointerup", () => { if (lit) light(); });
  // iOS scrolls the page to show the hidden text box; Palco makes room for the keyboard itself
  const settle = () => { scrollTo(0, 0); app.palco_wake(); };
  visualViewport?.addEventListener("resize", settle);
  visualViewport?.addEventListener("scroll", settle);
}

start().catch((e) => {
  console.error(e);
  $("wait").hidden = true;
  say(`<p>${t.failed}</p><small></small>`, t.reload).then(() => location.reload());
  $("note").querySelector("small").textContent = String(e);
});
