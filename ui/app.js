"use strict";
const T = window.__TAURI__;
const inv = (c, a) => T.core.invoke(c, a);
const $ = (s) => document.querySelector(s);
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

/* ---------------- settings ---------------- */
const S = Object.assign({ mode: "auto", theme: "blue", font: "sahel", size: 22 },
  JSON.parse(localStorage.getItem("kp.settings") || "{}"));
let marks = JSON.parse(localStorage.getItem("kp.marks") || "[]");
const mq = matchMedia("(prefers-color-scheme: dark)");

function applySettings() {
  const r = document.documentElement;
  r.dataset.theme = S.theme;
  r.dataset.font = S.font;
  r.dataset.mode = S.mode === "auto" ? (mq.matches ? "dark" : "light") : S.mode;
  r.style.setProperty("--fs", S.size + "px");
  document.querySelectorAll(".seg").forEach((g) =>
    g.querySelectorAll("button").forEach((b) => b.classList.toggle("on", S[g.dataset.key] === b.dataset.v)));
  $("#size").value = S.size;
  $("#sizev").textContent = S.size;
  localStorage.setItem("kp.settings", JSON.stringify(S));
}
mq.addEventListener("change", applySettings);
document.querySelectorAll(".seg button").forEach((b) =>
  b.addEventListener("click", () => { S[b.parentElement.dataset.key] = b.dataset.v; applySettings(); }));
$("#size").addEventListener("input", (e) => { S.size = +e.target.value; applySettings(); });

/* ---------------- portraits ---------------- */
const imgCache = new Map();
const hue = (s) => { let h = 0; for (const c of s) h = (h * 31 + c.codePointAt(0)) % 360; return h; };
function avatar(name) {
  const d = document.createElement("div");
  d.className = "av";
  d.style.background = `hsl(${hue(name)} 38% 42%)`;
  d.textContent = [...name][0] || "؟";
  d.dataset.name = name;
  return d;
}
async function loadPortrait(el) {
  const name = el.dataset.name;
  if (!imgCache.has(name)) imgCache.set(name, await inv("portrait", { name }));
  const src = imgCache.get(name);
  if (src) { el.style.background = "none"; el.innerHTML = `<img alt="" src="${src}">`; }
}
const io = new IntersectionObserver((es) => es.forEach((e) => {
  if (e.isIntersecting) { io.unobserve(e.target); loadPortrait(e.target); }
}), { rootMargin: "200px" });
const watch = (el) => io.observe(el);

/* ---------------- navigation ---------------- */
const view = $("#view");
const stack = [];
let cur = null;
function go(route, push = true) {
  if (push && cur) stack.push(cur);
  cur = route;
  render();
}
function back() { if (stack.length) { cur = stack.pop(); render(); } }
$("#back").addEventListener("click", back);
$("#title").addEventListener("click", () => { stack.length = 0; go({ v: "home" }, false); });
$("#b-marks").addEventListener("click", () => go({ v: "marks" }));
$("#b-search").addEventListener("click", openSearch);
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") { closeSearch(); $("#settings").hidden = true; }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") { e.preventDefault(); openSearch(); }
});

async function render() {
  $("#back").hidden = !stack.length;
  document.body.classList.toggle("home", cur.v === "home");
  view.scrollTop = 0;
  const r = cur;
  if (r.v === "home") return home();
  if (r.v === "poet") return poet(r);
  if (r.v === "poem") return poemView(r);
  if (r.v === "marks") return marksView();
}

let allPoets = null;
const getPoets = async () => (allPoets ||= await inv("poets"));
async function home() {
  $("#title").textContent = "شیعرە کوردییەکان";
  const ps = await getPoets();
  const g = document.createElement("div");
  g.className = "grid";
  for (const p of ps) {
    const b = document.createElement("button");
    b.className = "poet";
    b.title = p.npoems + " شیعر";
    const av = avatar(p.name);
    const nm = document.createElement("span");
    nm.className = "n"; nm.textContent = p.name;
    b.append(av, nm);
    b.addEventListener("click", () => go({ v: "poet", id: p.id, name: p.name }));
    g.append(b);
    watch(av);
  }
  view.replaceChildren(g);
  view.scrollTop = 0;
}

async function poet(r) {
  $("#title").textContent = r.name;
  const bks = await inv("books", { poetId: r.id });
  const bid = r.book ?? bks[0]?.id;
  const hero = document.createElement("div");
  hero.className = "hero";
  const av = avatar(r.name);
  hero.append(av);
  const h = document.createElement("div");
  h.innerHTML = `<h2>${esc(r.name)}</h2><small>${bks.length} کتێب · ${bks.reduce((a, b) => a + b.npoems, 0)} شیعر</small>`;
  hero.append(h);
  watch(av);
  const chips = document.createElement("div");
  chips.className = "chips";
  bks.forEach((b) => {
    const c = document.createElement("button");
    c.className = "chip" + (b.id === bid ? " on" : "");
    c.textContent = `${b.name} (${b.npoems})`;
    c.addEventListener("click", () => { cur = { ...r, book: b.id }; render(); });
    chips.append(c);
  });
  const list = document.createElement("div");
  list.className = "list";
  const ps = bid ? await inv("poems", { bookId: bid }) : [];
  ps.forEach((p, i) => {
    const b = document.createElement("button");
    b.className = "row";
    b.innerHTML = `<b>${i + 1}</b><span>${esc(p.title)}</span>`;
    b.addEventListener("click", () => go({ v: "poem", id: p.id, ids: ps.map((x) => x.id) }));
    list.append(b);
  });
  view.replaceChildren(hero, chips, list);
}

function bodyHTML(t) {
  return t.split(/\n{2,}/).map((st) =>
    "<p>" + st.split("\n").map((l) => esc(l).replace(/ {2,}/g, '<span class="gap"></span>')).join("<br>") + "</p>").join("");
}

async function poemView(r) {
  const p = await inv("poem", { id: r.id });
  $("#title").textContent = p.poet;
  let ids = r.ids;
  if (!ids) ids = (await inv("poems", { bookId: p.book_id })).map((x) => x.id);
  const i = ids.indexOf(p.id);
  const on = marks.includes(p.id);
  const d = document.createElement("article");
  d.className = "poem";
  d.innerHTML = `
    <h2>${esc(p.title)}</h2>
    <div class="meta"><a id="lp">${esc(p.poet)}</a> · <a id="lb">${esc(p.book)}</a></div>
    ${p.about ? `<div class="about">${esc(p.about)}</div>` : ""}
    <div class="tools">
      <button class="ib" id="mk" title="نیشانە"><svg viewBox="0 0 24 24" style="fill:${on ? "currentColor" : "none"}"><path d="M6 4h12v17l-6-4-6 4z"/></svg></button>
      <button class="ib" id="fm" title="بچووککردنەوە"><svg viewBox="0 0 24 24"><path d="M5 12h14"/></svg></button>
      <button class="ib" id="fp" title="گەورەکردن"><svg viewBox="0 0 24 24"><path d="M5 12h14M12 5v14"/></svg></button>
      <button class="ib" id="cp" title="لەبەرگرتنەوە"><svg viewBox="0 0 24 24"><rect x="8" y="8" width="11" height="12" rx="2"/><path d="M5 15V6a2 2 0 012-2h8"/></svg></button>
    </div>
    <div class="body">${bodyHTML(p.body)}</div>
    <div class="pn">
      <button class="btn ghost" id="pv" ${i > 0 ? "" : "disabled"}>پێشوو ›</button>
      <button class="btn ghost" id="nx" ${i < ids.length - 1 ? "" : "disabled"}>‹ دواتر</button>
    </div>`;
  view.replaceChildren(d);
  d.querySelector("#lp").onclick = () => go({ v: "poet", id: p.poet_id, name: p.poet });
  d.querySelector("#lb").onclick = () => go({ v: "poet", id: p.poet_id, name: p.poet, book: p.book_id });
  d.querySelector("#pv").onclick = () => { cur = { v: "poem", id: ids[i - 1], ids }; render(); };
  d.querySelector("#nx").onclick = () => { cur = { v: "poem", id: ids[i + 1], ids }; render(); };
  d.querySelector("#mk").onclick = () => {
    marks = marks.includes(p.id) ? marks.filter((x) => x !== p.id) : [...marks, p.id];
    localStorage.setItem("kp.marks", JSON.stringify(marks));
    render();
  };
  d.querySelector("#fm").onclick = () => { S.size = Math.max(14, S.size - 2); applySettings(); };
  d.querySelector("#fp").onclick = () => { S.size = Math.min(34, S.size + 2); applySettings(); };
  d.querySelector("#cp").onclick = () => navigator.clipboard?.writeText(`${p.title}\n${p.poet}\n\n${p.body}`);
}

async function marksView() {
  $("#title").textContent = "نیشانەکراوەکان";
  if (!marks.length) { view.innerHTML = '<div class="empty">هێشتا هیچ شیعرێک نیشانە نەکراوە</div>'; return; }
  const list = document.createElement("div");
  list.className = "list";
  for (const id of marks) {
    const p = await inv("poem", { id });
    const b = document.createElement("button");
    b.className = "row";
    b.innerHTML = `<span>${esc(p.title)}</span><b style="margin-inline-start:auto">${esc(p.poet)}</b>`;
    b.addEventListener("click", () => go({ v: "poem", id }));
    list.append(b);
  }
  view.replaceChildren(list);
}

/* ---------------- search ---------------- */
const normK = (s) => s.replace(/[\u064B-\u0652\u0640\u200c\u200d]/g, "")
  .replace(/[يىێ]/g, "ی").replace(/ك/g, "ک").replace(/[هھةۀ]/g, "ە").replace(/[ؤۆ]/g, "و").toLowerCase();
let sfilter = localStorage.getItem("kp.sf") || "text";
function markFilter() {
  document.querySelectorAll("#sf button").forEach((b) => b.classList.toggle("on", b.dataset.v === sfilter));
  $("#q").placeholder = sfilter === "poets" ? "گەڕان بەپێی ناوی شاعیر…" : "گەڕان لە ناو نووسراوەی شیعرەکان…";
}
document.querySelectorAll("#sf button").forEach((b) => b.addEventListener("click", () => {
  sfilter = b.dataset.v; localStorage.setItem("kp.sf", sfilter); markFilter(); runSearch(); $("#q").focus();
}));
let st;
function openSearch() { markFilter(); $("#search").hidden = false; $("#q").focus(); $("#q").select(); }
function closeSearch() { $("#search").hidden = true; }
$("#sclose").onclick = closeSearch;
$("#search").addEventListener("mousedown", (e) => { if (e.target.id === "search") closeSearch(); });
async function runSearch() {
  const q = $("#q").value, box = $("#results");
  if (q.trim().length < (sfilter === "poets" ? 1 : 2)) { box.innerHTML = ""; return; }
  if (sfilter === "poets") {
    const nq = normK(q.trim());
    const ps = (await getPoets()).filter((p) => normK(p.name).includes(nq)).slice(0, 60);
    if (!ps.length) { box.innerHTML = '<div class="empty">هیچ شاعیرێک نەدۆزرایەوە</div>'; return; }
    box.replaceChildren(...ps.map((p) => {
      const b = document.createElement("button");
      b.className = "pr";
      const av = avatar(p.name);
      const t = document.createElement("div");
      t.innerHTML = `<b>${esc(p.name)}</b><br><small style="color:var(--mu)">${p.npoems} شیعر</small>`;
      b.append(av, t);
      b.onclick = () => { closeSearch(); go({ v: "poet", id: p.id, name: p.name }); };
      watch(av);
      return b;
    }));
    return;
  }
  const hs = await inv("search", { q });
  if (!hs.length) { box.innerHTML = '<div class="empty">هیچ ئەنجامێک نەدۆزرایەوە</div>'; return; }
  box.replaceChildren(...hs.map((h) => {
    const b = document.createElement("button");
    b.className = "hit";
    b.innerHTML = `<b>${esc(h.title)}</b><small>${esc(h.poet)}</small><i>…${esc(h.snippet)}…</i>`;
    b.onclick = () => { closeSearch(); go({ v: "poem", id: h.id }); };
    return b;
  }));
}
$("#q").addEventListener("input", () => { clearTimeout(st); st = setTimeout(runSearch, 200); });

/* ---------------- settings panel + portrait download ---------------- */
$("#b-set").onclick = () => { $("#settings").hidden = false; };
$("#setclose").onclick = () => { $("#settings").hidden = true; };
$("#settings").addEventListener("mousedown", (e) => { if (e.target.id === "settings") e.currentTarget.hidden = true; });

$("#dl").onclick = async () => {
  const note = $("#dlst");
  note.innerHTML = 'دەستپێکرد… <div class="bar"><div id="bf"></div></div>';
  $("#dl").disabled = true;
  try { await inv("fetch_portraits"); } catch (e) { note.textContent = "هەڵە: " + e; $("#dl").disabled = false; }
};
T.event.listen("portrait-progress", (e) => {
  const { done, total, ok } = e.payload;
  const bf = $("#bf");
  if (bf) bf.style.width = Math.round((done / total) * 100) + "%";
  $("#dlst").firstChild.textContent = `${done} / ${total} — ${ok} وێنە`;
});
T.event.listen("portrait-done", (e) => {
  const { ok, total, error, found, log } = e.payload;
  $("#dl").disabled = false;
  imgCache.clear();
  $("#dlst").textContent = ok
    ? `تەواو بوو: ${ok} وێنە لە ${total}.`
    : `هیچ وێنەیەک نەدۆزرایەوە (شاعیری دۆزراوە لە allekok: ${found}). ${error ? "هەڵە: " + error + ". " : ""}فایلی ${log} ببینە.`;
  if (cur && cur.v === "home") render();
});

applySettings();
go({ v: "home" }, false);
