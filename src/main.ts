import { api, isMock } from "./api";
import {
  CATEGORY_LABEL, CHIP_DOCS, FIELD_DOCS, MODULE_DOCS, NOTICES, PRESET_INTRO,
  noticeForMessage, translateMessage, type NoticeId,
} from "./content";
import { lang, setLang, t, tr, type Key } from "./i18n";
import type {
  Category, CpuCore, ModuleStatus, OperationReport, Overview, ResultStatus, SessionStatus, VideoPreset,
} from "./types";

// ------------------------------------------------------------------ state
interface UiState {
  overview: Overview | null;
  session: SessionStatus | null;
  busy: Key | null;
  error: string | null;
  showCustom: boolean;
  selected: Set<string>;
  cores: Set<number>;
  fpsMax: number;
  preset: VideoPreset;
  restorePoint: boolean;
  lastReport: { title: Key; report: OperationReport } | null;
}

const state: UiState = {
  overview: null, session: null, busy: null, error: null, showCustom: false,
  selected: new Set(), cores: new Set(), fpsMax: 0, preset: "competitive", restorePoint: true, lastReport: null,
};

const CATEGORY_ORDER: Category[] = ["power_cpu", "graphics_latency", "visuals_bloat", "network", "gpu_driver", "cs2_engine"];

// ------------------------------------------------------------------ helpers
const $ = <T extends HTMLElement = HTMLElement>(sel: string) => document.querySelector<T>(sel);
const esc = (s: unknown) =>
  String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
const msg = (m: string) => translateMessage(m, lang());

/** Small round "i" button. `target` = "module:<id>" | "notice:<id>" | "chip:<k>" | "field:<k>" | "preset:<k>" */
const info = (target: string, extraClass = "") =>
  `<button type="button" class="info ${extraClass}" data-info="${esc(target)}" title="${esc(t("moreInfo"))}" aria-label="${esc(t("moreInfo"))}">i</button>`;

const modName = (m: ModuleStatus) => (MODULE_DOCS[m.id] ? tr(MODULE_DOCS[m.id].name) : m.name);
const modWhat = (m: ModuleStatus) => (MODULE_DOCS[m.id] ? tr(MODULE_DOCS[m.id].what) : m.description);

function initFromOverview(o: Overview) {
  const ls = o.lastSettings;
  state.fpsMax = ls.fps_max || o.suggestedFpsMax;
  state.preset = ls.video_preset;
  state.restorePoint = ls.create_restore_point;
  state.selected = new Set(
    ls.profile === "custom" && ls.selected_modules.length ? ls.selected_modules : o.modules.filter((m) => m.applied).map((m) => m.id),
  );
  const cpu = o.hardware.cpu;
  state.cores = new Set();
  if (cpu && ls.affinity_mask) {
    for (const c of cpu.cores) {
      if (c.logical_processors.some((lp) => lp < 53 && Math.floor(ls.affinity_mask! / 2 ** lp) % 2 === 1)) state.cores.add(c.index);
    }
  }
}

// ------------------------------------------------------------------ notices (banners)
interface Notice { id: NoticeId | null; tone: "warn" | "bad" | "note"; text: string }

function notices(o: Overview): Notice[] {
  const h = o.hardware;
  const ro = lang() === "ro";
  const list: Notice[] = [];
  if (isMock) list.push({ id: "preview", tone: "note", text: t("preview") });
  if (!h.is_admin)
    list.push({ id: "not_admin", tone: "bad", text: ro ? "Aplicația nu rulează ca Administrator – nicio modificare nu este posibilă." : "Not running as Administrator – no changes are possible." });
  const r = h.ram;
  if (r && r.xmp === "off") {
    const text = r.part_number_speed
      ? ro
        ? `RAM-ul este specificat la ${r.part_number_speed} MT/s, dar rulează la ${r.configured_speed} MT/s (JEDEC). Activează XMP/EXPO în BIOS pentru un câștig mare la FPS 1% low în CS2.`
        : `RAM is rated ${r.part_number_speed} MT/s but runs at ${r.configured_speed} MT/s (JEDEC). Enable XMP/EXPO in BIOS for a large CS2 1% low FPS gain.`
      : ro
        ? `${r.memory_type} la ${r.configured_speed} MT/s este o viteză JEDEC de bază – XMP/EXPO este probabil dezactivat.`
        : `${r.memory_type} at ${r.configured_speed} MT/s is a JEDEC base speed – XMP/EXPO is probably disabled.`;
    list.push({ id: "xmp_off", tone: "warn", text });
  }
  if (h.gpu?.rebar === "disabled")
    list.push({ id: "rebar_off", tone: "warn", text: ro ? "Resizable BAR pare dezactivat. Poate fi activat din BIOS (opțional, câștig mic în CS2)." : "Resizable BAR appears disabled. It can be enabled in the BIOS (optional, small gain in CS2)." });
  if (!h.cs2)
    list.push({ id: "cs2_missing", tone: "warn", text: ro ? "Instalarea CS2 nu a fost găsită – modulele CS2 vor fi omise." : "CS2 installation not found – CS2 Engine modules will be skipped." });
  // Backend warnings not already covered above (e.g. WMI failures)
  for (const w of h.warnings) {
    if (/JEDEC|XMP|Resizable BAR|CS2 installation not found/i.test(w)) continue;
    const id = noticeForMessage(w);
    list.push({ id, tone: "warn", text: id === "wmi_failed" ? `${tr(NOTICES.wmi_failed.title)}: ${w}` : msg(w) });
  }
  return list;
}

const banner = (n: Notice) =>
  `<div class="banner ${n.tone}"><span>${esc(n.text)}</span>${n.id ? info(`notice:${n.id}`, "on-banner") : ""}</div>`;

// ------------------------------------------------------------------ status bar
function chip(key: "ram" | "cpu" | "gpu" | "rebar", label: string, value: string, tone: "ok" | "warn" | "bad" | "neutral", title = "") {
  return `<div class="chip ${tone}" title="${esc(title)}">
    <div class="chip-text"><span class="chip-label">${esc(label)}</span><span class="chip-value">${value}</span></div>
    ${info(`chip:${key}`, "on-chip")}</div>`;
}

function statusBar(o: Overview) {
  const h = o.hardware;
  const r = h.ram;
  const ram = r
    ? chip("ram", "RAM", `${r.total_gb} GB ${esc(r.memory_type)} · ${r.configured_speed} MT/s · ${r.xmp === "active" ? t("xmpOn") : r.xmp === "off" ? t("xmpOff") : t("xmpUnknown")}`,
        r.xmp === "active" ? "ok" : r.xmp === "off" ? "bad" : "neutral",
        `${r.module_count} × ${r.part_numbers[0] ?? ""} · ${r.part_number_speed ?? r.rated_speed} MT/s`)
    : chip("ram", "RAM", t("unknown"), "neutral");
  const c = h.cpu;
  const cpu = c
    ? chip("cpu", "CPU", c.is_hybrid ? `${c.p_cores}P + ${c.e_cores}E · ${c.logical_processors} ${t("threads")}` : `${c.physical_cores} ${t("cores")} · ${c.logical_processors} ${t("threads")}`, "neutral", c.name)
    : chip("cpu", "CPU", t("unknown"), "neutral");
  const g = h.gpu;
  const gpu = g
    ? chip("gpu", "GPU", `${esc(g.vendor.toUpperCase())} · ${esc(shortGpu(g.name))}${g.refresh_rate ? ` · ${g.refresh_rate} Hz` : ""}`, "neutral", `${g.name} — driver ${g.driver_version}`)
    : chip("gpu", "GPU", t("unknown"), "neutral");
  const rebar = g
    ? chip("rebar", "ReBAR", g.rebar === "enabled" ? t("enabled") : g.rebar === "disabled" ? t("disabled") : t("unknownCap"),
        g.rebar === "enabled" ? "ok" : g.rebar === "disabled" ? "warn" : "neutral", g.largest_bar_mb ? `BAR: ${g.largest_bar_mb} MB` : "")
    : "";
  return `
  <header class="statusbar">
    <div class="brand"><span class="logo"></span><div><b>CS2 Optimizer</b><small>${esc(h.os)}</small></div></div>
    <div class="chips">${ram}${cpu}${gpu}${rebar}</div>
    <div class="bar-right">
      <div class="pills">
        <span id="session-pill" class="pill">${esc(sessionText())}</span>
        <span class="pill ${h.is_admin ? "ok" : "bad"}">${h.is_admin ? t("admin") : t("notElevated")}</span>
        <span class="pill ${h.cs2 ? "ok" : "warn"}" title="${esc(h.cs2?.exe_path ?? "")}">${h.cs2 ? t("cs2Found") : t("cs2NotFound")}</span>
      </div>
      <div class="bar-actions">
        <button class="ghost small" data-action="rescan" ${state.busy ? "disabled" : ""}>${t("rescan")}</button>
        <button class="ghost small lang" data-action="toggle-lang" title="${esc(t("switchLangTitle"))}">🌐 ${t("switchLang")}</button>
      </div>
    </div>
  </header>`;
}

const shortGpu = (n: string) => n.replace(/^(NVIDIA|AMD|Intel\(R\))\s*/i, "").replace(/GeForce\s*/i, "");

function sessionText() {
  const s = state.session;
  if (!s) return t("sessionWaiting");
  if (!s.cs2_running) return `${t("cs2NotRunning")} · ${t("timer")} ${s.current_resolution_ms?.toFixed(2) ?? "?"} ms`;
  const parts = [`${t("cs2Running")} (pid ${s.pid})`];
  if (s.timer_enabled) parts.push(s.timer_active ? `0.5 ms ${t("timer")} ✓` : t("timerPending"));
  if (s.affinity_mask) parts.push(s.affinity_applied ? t("affinityOk") : t("affinityPending"));
  return parts.join(" · ");
}

// ------------------------------------------------------------------ main cards
type Kind = "basic" | "full" | "custom";
const inPreset = (kind: Kind, m: ModuleStatus) => (kind === "basic" ? m.in_basic : kind === "full" ? m.in_full : state.selected.has(m.id));

function modeCard(kind: Kind, o: Overview) {
  const list = o.modules.filter((m) => inPreset(kind, m));
  const applied = list.filter((m) => m.applied).length;
  const meta = {
    basic: { title: t("basicTitle"), tag: t("basicTag"), desc: t("basicDesc"), btn: t("basicBtn") },
    full: { title: t("fullTitle"), tag: t("fullTag"), desc: t("fullDesc"), btn: t("fullBtn") },
    custom: { title: t("customTitle"), tag: t("customTag"), desc: t("customDesc"), btn: state.showCustom ? t("hideOptions") : t("configure") },
  }[kind];
  const pct = list.length ? Math.round((applied / list.length) * 100) : 0;
  return `
  <article class="card mode ${kind}">
    <div class="card-head"><h2>${meta.title}</h2><div class="head-right"><span class="tag">${meta.tag}</span>${info(`preset:${kind}`)}</div></div>
    <p>${meta.desc}</p>
    <button class="linkish" data-info="preset:${kind}">${t("whatChanges")} →</button>
    <div class="meter" title="${applied}/${list.length}"><i style="width:${pct}%"></i></div>
    <div class="card-foot">
      <span class="muted">${applied}/${list.length} ${t("applied")}</span>
      <button class="${kind === "custom" ? "ghost" : "primary"}" data-action="${kind === "custom" ? "toggle-custom" : `apply-${kind}`}" ${state.busy && kind !== "custom" ? "disabled" : ""}>${meta.btn}</button>
    </div>
  </article>`;
}

// ------------------------------------------------------------------ custom panel
function coreTile(c: CpuCore) {
  const on = state.cores.has(c.index);
  const label = c.is_performance ? `P${c.index}` : `E${c.index}`;
  return `<label class="core ${c.is_performance ? "p" : "e"} ${on ? "on" : ""}" title="LP: ${c.logical_processors.join(", ")}">
    <input type="checkbox" data-core="${c.index}" ${on ? "checked" : ""}/><b>${label}</b><small>LP ${c.logical_processors.join("/")}</small></label>`;
}

function moduleRow(m: ModuleStatus) {
  const on = state.selected.has(m.id);
  const status = m.applied ? `<span class="badge ok">${t("badgeApplied")}</span>` : m.has_backup ? `<span class="badge warn">${t("badgeChanged")}</span>` : "";
  const nid = m.unavailable_reason ? noticeForMessage(m.unavailable_reason) : null;
  const reason = m.unavailable_reason
    ? `<div class="reason">${esc(msg(m.unavailable_reason))}${nid ? info(`notice:${nid}`, "tiny") : ""}</div>`
    : "";
  return `<div class="module ${on ? "on" : ""}">
    <label class="module-main">
      <input type="checkbox" class="switch" data-module="${esc(m.id)}" ${on ? "checked" : ""}/>
      <div class="module-body">
        <div class="module-title">${esc(modName(m))} ${status} ${m.requires_reboot ? `<span class="badge">${t("badgeReboot")}</span>` : ""}
          ${m.in_basic ? `<span class="badge dim">Basic</span>` : ""}${m.in_full ? `<span class="badge dim">Full</span>` : ""}</div>
        <div class="module-desc">${esc(modWhat(m))}</div>
      </div>
    </label>
    ${info(`module:${m.id}`)}${reason}
  </div>`;
}

function gpuAdvisory(o: Overview) {
  const v = o.hardware.gpu?.vendor;
  const ro = lang() === "ro";
  if (v === "nvidia")
    return ro
      ? `<div class="advisory"><b>NVIDIA Control Panel → Gestionare setări 3D → Setări program → cs2.exe</b>
      <ul><li>Shader Cache Size: <b>Unlimited</b> (Setări globale)</li><li>Mod gestionare energie: <b>Preferă performanța maximă</b></li>
      <li>Low Latency Mode: Off (CS2 folosește Reflex) · Vertical sync: Off</li></ul>
      <small>Acestea sunt stocate în baza de profiluri a driverului NVIDIA, nu în registru, așa că sunt afișate aici în loc să fie schimbate pe ascuns.</small></div>`
      : `<div class="advisory"><b>NVIDIA Control Panel → Manage 3D settings → Program settings → cs2.exe</b>
      <ul><li>Shader Cache Size: <b>Unlimited</b> (Global settings)</li><li>Power management mode: <b>Prefer maximum performance</b></li>
      <li>Low Latency Mode: Off (CS2 uses Reflex) · Vertical sync: Off</li></ul>
      <small>These live in NVIDIA's driver profile database, not the registry, so they are listed here instead of being changed silently.</small></div>`;
  if (v === "amd")
    return ro
      ? `<div class="advisory"><b>AMD Software: Adrenalin → Jocuri → Counter-Strike 2</b>
      <ul><li>Radeon Anti-Lag: <b>On</b> · Radeon Chill: Off · Wait for Vertical Refresh: Always Off</li>
      <li>Grafică → Avansat → Shader Cache: <b>AMD Optimized</b> (implicit; resetează-l după actualizări mari de driver)</li></ul></div>`
      : `<div class="advisory"><b>AMD Software: Adrenalin → Gaming → Counter-Strike 2</b>
      <ul><li>Radeon Anti-Lag: <b>On</b> · Radeon Chill: Off · Wait for Vertical Refresh: Always Off</li>
      <li>Graphics → Advanced → Shader Cache: <b>AMD Optimized</b> (default; reset it after big driver updates)</li></ul></div>`;
  return "";
}

function customPanel(o: Overview) {
  if (!state.showCustom) return "";
  const cpu = o.hardware.cpu;
  const groups = CATEGORY_ORDER.map((cat) => {
    const mods = o.modules.filter((m) => m.category === cat);
    if (!mods.length) return "";
    return `<section class="group"><h3>${esc(tr(CATEGORY_LABEL[cat]))}</h3>${mods.map(moduleRow).join("")}${cat === "gpu_driver" ? gpuAdvisory(o) : ""}</section>`;
  }).join("");
  const refresh = o.hardware.gpu?.refresh_rate;
  return `
  <section class="card custom-panel">
    <div class="custom-grid">
      <div class="field">
        <div class="field-label"><label for="fps">fps_max</label>${info("field:fps", "tiny")}</div>
        <input id="fps" type="number" min="0" max="1000" step="1" value="${state.fpsMax}"/>
        <small>${t("fpsHint")} <a href="#" data-action="fps-suggest">${o.suggestedFpsMax}</a>${refresh ? ` (${t("fpsHintRefresh", { hz: refresh })})` : ""}.</small>
      </div>
      <div class="field">
        <div class="field-label"><label>${t("videoPreset")}</label>${info("field:preset", "tiny")}</div>
        <div class="seg">
          <button class="${state.preset === "competitive" ? "on" : ""}" data-preset="competitive">${t("competitive")}</button>
          <button class="${state.preset === "max_fps" ? "on" : ""}" data-preset="max_fps">${t("maxFps")}</button>
        </div>
        <small>${state.preset === "competitive" ? t("competitiveDesc") : t("maxFpsDesc")}</small>
      </div>
      <div class="field">
        <div class="field-label"><label>${t("safety")}</label>${info("field:safety", "tiny")}</div>
        <label class="check"><input type="checkbox" id="restore-point" ${state.restorePoint ? "checked" : ""}/> ${t("restorePoint")}</label>
        <small>${t("backupNote")}</small>
      </div>
    </div>

    <div class="affinity">
      <div class="affinity-head">
        <div class="field-label"><h3>${t("affinityTitle")}</h3>${info("field:affinity", "tiny")}</div>
        <div class="quick">
          ${cpu?.is_hybrid ? `<button class="ghost small" data-action="cores-p">${t("pOnly")}</button>` : ""}
          <button class="ghost small" data-action="cores-all">${t("all")}</button>
          <button class="ghost small" data-action="cores-none">${t("none")}</button>
        </div>
      </div>
      <p class="muted">${t("affinityDesc")}</p>
      <div class="cores">${cpu ? cpu.cores.map(coreTile).join("") : `<span class="muted">${t("topologyUnavailable")}</span>`}</div>
    </div>

    <div class="groups">${groups}</div>
    <div class="custom-foot">
      <span class="muted">${t("selectedCount", { n: state.selected.size })}</span>
      <button class="primary" data-action="apply-custom" ${state.busy ? "disabled" : ""}>${t("applyCustom")}</button>
    </div>
  </section>`;
}

// ------------------------------------------------------------------ modals
function showModal(html: string, wide = false) {
  const root = $("#modal-root")!;
  root.innerHTML = `<div class="modal-backdrop" data-action="close-modal"></div><div class="modal ${wide ? "wide" : ""}" role="dialog">${html}</div>`;
  root.classList.add("open");
}
function closeModal() {
  const root = $("#modal-root")!;
  root.classList.remove("open");
  root.innerHTML = "";
}
const closeBtn = () => `<div class="modal-foot"><button class="primary" data-action="close-modal">${t("close")}</button></div>`;
const section = (h: string, body: string) => `<section class="info-sec"><h4>${h}</h4>${body}</section>`;

function confirmModal(title: string, body: string, okLabel: string, danger = false): Promise<boolean> {
  return new Promise((resolve) => {
    showModal(`<h2>${esc(title)}</h2><div class="modal-body"><p>${esc(body)}</p></div>
      <div class="modal-foot"><button class="ghost" data-c="no">${t("cancel")}</button><button class="${danger ? "danger" : "primary"}" data-c="yes">${esc(okLabel)}</button></div>`);
    const root = $("#modal-root")!;
    root.addEventListener("click", function h(e) {
      const el = (e.target as HTMLElement).closest<HTMLElement>("[data-c],[data-action='close-modal']");
      if (!el) return;
      root.removeEventListener("click", h);
      closeModal();
      resolve(el.dataset.c === "yes");
    });
  });
}

function moduleInfoHtml(id: string): string {
  const o = state.overview;
  const m = o?.modules.find((x) => x.id === id);
  const d = MODULE_DOCS[id];
  const name = d ? tr(d.name) : m?.name ?? id;
  const statusBits: string[] = [];
  if (m) {
    statusBits.push(m.applied ? `<span class="badge ok">${t("badgeApplied")}</span>` : m.has_backup ? `<span class="badge warn">${t("badgeChanged")}</span>` : `<span class="badge dim">—</span>`);
    if (m.requires_reboot) statusBits.push(`<span class="badge">${t("badgeReboot")}</span>`);
    if (m.in_basic) statusBits.push(`<span class="badge dim">Basic</span>`);
    if (m.in_full) statusBits.push(`<span class="badge dim">Full</span>`);
  }
  const nid = m?.unavailable_reason ? noticeForMessage(m.unavailable_reason) : null;
  const unavailable = m?.unavailable_reason
    ? `<div class="banner warn"><span><b>${t("unavailableHere")}:</b> ${esc(msg(m.unavailable_reason))}</span>${nid ? info(`notice:${nid}`, "on-banner") : ""}</div>`
    : "";
  if (!d) return `<h2>${esc(name)}</h2><div class="summary">${statusBits.join(" ")}</div>${unavailable}<p>${esc(m?.description ?? "")}</p>${closeBtn()}`;
  return `<h2>${esc(name)}</h2>
    <div class="summary">${statusBits.join(" ")}</div>${unavailable}
    ${section(t("hWhat"), `<p>${esc(tr(d.what))}</p>`)}
    ${section(t("hMeaning"), `<p>${esc(tr(d.meaning))}</p>`)}
    ${section(t("hChange"), `<pre class="change">${esc(d.change)}</pre>`)}
    ${section(t("hRevert"), `<p>${esc(d.revert ? tr(d.revert) : t("revertDefault"))}</p>`)}
    ${section(t("hRisk"), `<p>${esc(tr(d.risk))}</p>`)}
    ${closeBtn()}`;
}

function noticeInfoHtml(id: NoticeId): string {
  const n = NOTICES[id];
  return `<h2>${esc(tr(n.title))}</h2>
    ${section(t("hWhy"), `<p>${esc(tr(n.why))}</p>`)}
    ${section(t("hHow"), `<ol class="steps">${n.steps[lang()].map((s) => `<li>${esc(s)}</li>`).join("")}</ol>`)}
    ${n.caution ? `<div class="banner bad"><span><b>${t("hCaution")}:</b> ${esc(tr(n.caution))}</span></div>` : ""}
    ${closeBtn()}`;
}

function simpleInfoHtml(d: { title: { en: string; ro: string }; body: { en: string; ro: string }; extra?: { en: string; ro: string } }, notice?: NoticeId) {
  return `<h2>${esc(tr(d.title))}</h2><p>${esc(tr(d.body))}</p>${d.extra ? `<p class="muted">${esc(tr(d.extra))}</p>` : ""}
    ${notice ? `<p><button class="ghost small" data-info="notice:${notice}">${esc(tr(NOTICES[notice].title))} →</button></p>` : ""}
    ${closeBtn()}`;
}

function presetInfoHtml(kind: Kind): string {
  const o = state.overview!;
  const title = kind === "basic" ? t("basicTitle") : kind === "full" ? t("fullTitle") : t("customTitle");
  const included = o.modules.filter((m) => inPreset(kind, m));
  const excluded = o.modules.filter((m) => !inPreset(kind, m));
  const preset = kind === "full" ? "max_fps" : kind === "basic" ? "competitive" : state.preset;
  const fps = kind === "custom" ? state.fpsMax : state.fpsMax || o.suggestedFpsMax;
  const facts = `<ul class="facts">
      <li>fps_max: <b>${fps === 0 ? "0 (∞)" : fps}</b></li>
      <li>${t("videoPreset")}: <b>${preset === "competitive" ? t("competitive") : t("maxFps")}</b></li>
      ${kind === "custom" ? `<li>${t("affinityTitle")}: <b>${state.cores.size ? [...state.cores].sort((a, b) => a - b).join(", ") : "—"}</b></li>` : ""}
    </ul>`;
  const groups = CATEGORY_ORDER.map((cat) => {
    const mods = included.filter((m) => m.category === cat);
    if (!mods.length) return "";
    return `<h4 class="cat">${esc(tr(CATEGORY_LABEL[cat]))}</h4>` + mods.map((m) => {
      const d = MODULE_DOCS[m.id];
      const badge = m.applied ? `<span class="badge ok">${t("badgeApplied")}</span>` : "";
      const reason = m.unavailable_reason ? `<div class="reason">${esc(msg(m.unavailable_reason))}</div>` : "";
      return `<details class="pmod"><summary><span>${esc(modName(m))}</span> ${badge}${m.requires_reboot ? ` <span class="badge">${t("badgeReboot")}</span>` : ""}</summary>
        <p>${esc(modWhat(m))}</p>${d ? `<pre class="change">${esc(d.change)}</pre>` : ""}${reason}
        <button class="ghost small" data-info="module:${m.id}">${t("moreInfo")} →</button></details>`;
    }).join("");
  }).join("");
  return `<h2>${esc(title)} — ${t("whatChanges")}</h2>
    <p>${esc(tr(PRESET_INTRO[kind]))}</p>${facts}
    ${section(`${t("hIncluded")} (${included.length})`, included.length ? groups : `<p class="muted">${t("noneSelected")}</p>`)}
    ${excluded.length ? section(`${t("hNotIncluded")} (${excluded.length})`, `<p class="muted">${excluded.map((m) => esc(modName(m))).join(" · ")}</p>`) : ""}
    ${closeBtn()}`;
}

function openInfo(target: string) {
  const [kind, id] = target.split(":");
  switch (kind) {
    case "module": return showModal(moduleInfoHtml(id), true);
    case "notice": return showModal(noticeInfoHtml(id as NoticeId), true);
    case "preset": return showModal(presetInfoHtml(id as Kind), true);
    case "chip": {
      const notice: NoticeId | undefined =
        id === "ram" && state.overview?.hardware.ram?.xmp === "off" ? "xmp_off"
        : id === "rebar" && state.overview?.hardware.gpu?.rebar === "disabled" ? "rebar_off" : undefined;
      return showModal(simpleInfoHtml(CHIP_DOCS[id as keyof typeof CHIP_DOCS], notice));
    }
    case "field": return showModal(simpleInfoHtml(FIELD_DOCS[id as keyof typeof FIELD_DOCS]));
  }
}

function reportHtml(title: Key, r: OperationReport) {
  const counts = r.results.reduce<Record<string, number>>((a, x) => ((a[x.status] = (a[x.status] ?? 0) + 1), a), {});
  const label = (s: ResultStatus) => t(`st_${s}` as Key);
  const rows = r.results.map((x) => {
    const nid = x.message ? noticeForMessage(x.message) : null;
    const name = MODULE_DOCS[x.id] ? tr(MODULE_DOCS[x.id].name) : x.name;
    return `<li class="res ${x.status}"><span class="dot"></span><div class="res-body"><b>${esc(name)}</b>
      <span class="res-status">${label(x.status)}</span>${x.message ? `<div class="res-msg">${esc(msg(x.message))}${nid ? info(`notice:${nid}`, "tiny") : ""}</div>` : ""}</div>
      ${MODULE_DOCS[x.id] ? info(`module:${x.id}`) : ""}</li>`;
  }).join("");
  const rp = r.restore_point
    ? `<div class="banner ${/not created/i.test(r.restore_point) ? "warn" : "note"}"><span>${esc(msg(r.restore_point))}</span>${info("notice:restore_point", "on-banner")}</div>`
    : "";
  return `<h2>${esc(t(title))}</h2>
    <div class="summary">${Object.entries(counts).map(([k, v]) => `<span class="badge ${k}">${v} ${label(k as ResultStatus)}</span>`).join(" ")}</div>
    ${rp}
    ${r.reboot_required ? `<div class="banner warn"><span>${t("rebootBanner")}</span>${info("notice:reboot", "on-banner")}</div>` : ""}
    <ul class="results">${rows}</ul>
    <p class="muted small">${t("backupLabel")}: ${esc(r.backup_path)}</p>
    <div class="modal-foot"><button class="primary" data-action="close-modal">${t("done")}</button></div>`;
}

// ------------------------------------------------------------------ render
function render() {
  const app = $("#app")!;
  const o = state.overview;
  if (!o) {
    app.innerHTML = state.error
      ? `<div class="boot error"><h2>${t("couldNotStart")}</h2><p>${esc(state.error)}</p><button class="primary" data-action="rescan">${t("retry")}</button></div>`
      : `<div class="boot"><div class="spinner"></div>${t("scanning")}</div>`;
    return;
  }
  const openModal = $("#modal-root")?.classList.contains("open") ? $("#modal-root")!.innerHTML : null;
  app.innerHTML = `
    ${statusBar(o)}
    <div class="warnings">${notices(o).map(banner).join("")}</div>
    <main>
      <section class="modes">${modeCard("basic", o)}${modeCard("full", o)}${modeCard("custom", o)}</section>
      <section class="restore">
        <div class="restore-text"><b>${t("restoreTitle")}</b> ${info("field:restore", "tiny")}<span class="muted"> ${t("restoreDesc")} ${esc(o.backupPath)}</span></div>
        <div class="restore-actions">
          <button class="ghost small" data-action="open-data">${t("openBackup")}</button>
          <button class="danger" data-action="restore" ${state.busy || !o.modules.some((m) => m.has_backup) ? "disabled" : ""}>${t("restoreTitle")}</button>
        </div>
      </section>
      ${customPanel(o)}
    </main>
    ${state.busy ? `<div class="busy"><div class="spinner"></div>${t(state.busy)}</div>` : ""}
    <div id="modal-root"></div>`;
  if (openModal) {
    const root = $("#modal-root")!;
    root.innerHTML = openModal;
    root.classList.add("open");
  }
}

// ------------------------------------------------------------------ actions
async function run(busy: Key, fn: () => Promise<OperationReport>, title: Key) {
  state.busy = busy;
  render();
  try {
    const r = await fn();
    state.overview = await api.overview();
    state.busy = null;
    state.lastReport = { title, report: r };
    render();
    showModal(reportHtml(title, r), true);
  } catch (e) {
    state.busy = null;
    render();
    showModal(`<h2>${t("error")}</h2><p>${esc(msg(String(e)))}</p><div class="modal-foot"><button class="primary" data-action="close-modal">${t("ok")}</button></div>`);
  }
}

async function load(rescan = false) {
  try {
    state.error = null;
    const o = rescan ? await api.rescan() : await api.overview();
    state.overview = o;
    initFromOverview(o);
  } catch (e) {
    state.error = String(e);
  }
  render();
}

function syncAffinityModule() {
  if (state.cores.size) state.selected.add("cpu.cs2_affinity");
  else state.selected.delete("cpu.cs2_affinity");
}

document.addEventListener("click", async (e) => {
  const target = e.target as HTMLElement;

  // "i" buttons and info links take priority and never toggle the surrounding control.
  const infoEl = target.closest<HTMLElement>("[data-info]");
  if (infoEl) {
    e.preventDefault();
    e.stopPropagation();
    return openInfo(infoEl.dataset.info!);
  }

  const el = target.closest<HTMLElement>("[data-action],[data-preset]");
  if (!el) return;
  const o = state.overview;
  if (el.dataset.preset) {
    state.preset = el.dataset.preset as VideoPreset;
    return render();
  }
  switch (el.dataset.action) {
    case "rescan":
      state.busy = "busyRescan";
      render();
      await load(true);
      state.busy = null;
      return render();
    case "toggle-lang":
      setLang(lang() === "en" ? "ro" : "en");
      render();
      // re-render an open report in the new language
      if ($("#modal-root")?.classList.contains("open") && state.lastReport && $(".results")) {
        showModal(reportHtml(state.lastReport.title, state.lastReport.report), true);
      } else {
        closeModal();
      }
      return;
    case "toggle-custom":
      state.showCustom = !state.showCustom;
      render();
      if (state.showCustom) $(".custom-panel")?.scrollIntoView({ behavior: "smooth" });
      return;
    case "apply-basic":
      if (await confirmModal(t("confirmBasicTitle"), t("confirmBasicBody"), t("basicBtn")))
        run("busyBasic", () => api.applyProfile("basic", state.fpsMax || null), "basicTitle");
      return;
    case "apply-full":
      if (await confirmModal(t("confirmFullTitle"), t("confirmFullBody"), t("fullBtn")))
        run("busyFull", () => api.applyProfile("full", state.fpsMax || null), "fullTitle");
      return;
    case "apply-custom": {
      const fps = Number($<HTMLInputElement>("#fps")?.value ?? state.fpsMax) || 0;
      state.fpsMax = Math.max(0, Math.min(1000, Math.round(fps)));
      run("busyCustom", () => api.applyCustom({
        selectedModules: [...state.selected], fpsMax: state.fpsMax, affinityCores: [...state.cores],
        videoPreset: state.preset, createRestorePoint: state.restorePoint,
      }), "customTitle");
      return;
    }
    case "restore":
      if (await confirmModal(t("confirmRestoreTitle"), t("confirmRestoreBody"), t("restoreEverything"), true))
        run("busyRestore", () => api.restoreAll(), "restoreTitle");
      return;
    case "open-data":
      api.openDataDir().catch(() => {});
      return;
    case "close-modal":
      return closeModal();
    case "fps-suggest":
      e.preventDefault();
      if (o) state.fpsMax = o.suggestedFpsMax;
      return render();
    case "cores-all":
      state.cores = new Set(o?.hardware.cpu?.cores.map((c) => c.index) ?? []);
      syncAffinityModule();
      return render();
    case "cores-p":
      state.cores = new Set(o?.hardware.cpu?.cores.filter((c) => c.is_performance).map((c) => c.index) ?? []);
      syncAffinityModule();
      return render();
    case "cores-none":
      state.cores.clear();
      syncAffinityModule();
      return render();
  }
});

document.addEventListener("change", (e) => {
  const el = e.target as HTMLInputElement;
  if (el.dataset.module) {
    el.checked ? state.selected.add(el.dataset.module) : state.selected.delete(el.dataset.module);
    render();
  } else if (el.dataset.core) {
    const i = Number(el.dataset.core);
    el.checked ? state.cores.add(i) : state.cores.delete(i);
    syncAffinityModule();
    render();
  } else if (el.id === "fps") {
    state.fpsMax = Math.max(0, Math.min(1000, Math.round(Number(el.value) || 0)));
  } else if (el.id === "restore-point") {
    state.restorePoint = el.checked;
  }
});

document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && $("#modal-root")?.classList.contains("open")) closeModal();
});

async function pollSession() {
  try {
    state.session = await api.session();
    const pill = $("#session-pill");
    if (pill) {
      pill.textContent = sessionText();
      pill.className = `pill ${state.session.cs2_running ? "ok" : ""}`;
    }
  } catch {
    /* ignore */
  }
}

render();
load().then(pollSession);
setInterval(pollSession, 3000);
