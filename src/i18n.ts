// UI strings in English and Romanian. Long-form help texts live in content.ts.

export type Lang = "en" | "ro";
export type L = { en: string; ro: string };

const KEY = "cs2opt.lang";

let current: Lang = (() => {
  try {
    const v = localStorage.getItem(KEY);
    return v === "ro" || v === "en" ? v : "en";
  } catch {
    return "en";
  }
})();

export const lang = () => current;
export function setLang(l: Lang) {
  current = l;
  document.documentElement.lang = l;
  try {
    localStorage.setItem(KEY, l);
  } catch {
    /* storage unavailable – keep in memory */
  }
}
document.documentElement.lang = current;

/** Pick the current language from a bilingual value. */
export const tr = (v: L) => v[current];

const S = {
  // status bar
  admin: { en: "Administrator", ro: "Administrator" },
  notElevated: { en: "Not elevated", ro: "Fără drepturi admin" },
  cs2Found: { en: "CS2 found", ro: "CS2 găsit" },
  cs2NotFound: { en: "CS2 not found", ro: "CS2 negăsit" },
  rescan: { en: "Rescan", ro: "Rescanează" },
  switchLang: { en: "Română", ro: "English" },
  switchLangTitle: { en: "Traduce în română", ro: "Switch to English" },
  unknown: { en: "unknown", ro: "necunoscut" },
  xmpOn: { en: "XMP/EXPO on", ro: "XMP/EXPO activ" },
  xmpOff: { en: "XMP/EXPO off", ro: "XMP/EXPO inactiv" },
  xmpUnknown: { en: "XMP ?", ro: "XMP ?" },
  cores: { en: "cores", ro: "nuclee" },
  threads: { en: "threads", ro: "fire" },
  enabled: { en: "Enabled", ro: "Activ" },
  disabled: { en: "Disabled", ro: "Dezactivat" },
  unknownCap: { en: "Unknown", ro: "Necunoscut" },
  sessionWaiting: { en: "Session watcher…", ro: "Monitor sesiune…" },
  cs2NotRunning: { en: "CS2 not running", ro: "CS2 nu rulează" },
  cs2Running: { en: "CS2 running", ro: "CS2 rulează" },
  timer: { en: "timer", ro: "timer" },
  timerPending: { en: "timer pending", ro: "timer în așteptare" },
  affinityOk: { en: "affinity ✓", ro: "afinitate ✓" },
  affinityPending: { en: "affinity pending", ro: "afinitate în așteptare" },

  // banners
  preview: { en: "Preview mode (browser) – showing mock data. Run inside the app for real changes.", ro: "Mod previzualizare (browser) – date de test. Rulează aplicația pentru modificări reale." },

  // cards
  basicTitle: { en: "Basic Optimization", ro: "Optimizare de bază" },
  basicTag: { en: "Competitive", ro: "Competitiv" },
  basicDesc: { en: "Power plan, latency, network, GPU preference and CS2 config. Windows animations and visuals stay exactly as they are.", ro: "Plan de alimentare, latență, rețea, preferință GPU și configurare CS2. Animațiile și aspectul Windows rămân neschimbate." },
  basicBtn: { en: "Apply Basic", ro: "Aplică Basic" },
  fullTitle: { en: "Full Optim", ro: "Optimizare completă" },
  fullTag: { en: "Max FPS", ro: "FPS maxim" },
  fullDesc: { en: "Everything in Basic plus Best-Performance visuals, no transparency, SysMain/DiagTrack/Game Bar off, and the Max-FPS CS2 video preset.", ro: "Tot ce are Basic, plus efecte vizuale pe Performanță maximă, fără transparență, SysMain/DiagTrack/Game Bar oprite și presetul video Max FPS." },
  fullBtn: { en: "Apply Full", ro: "Aplică Full" },
  customTitle: { en: "Custom", ro: "Personalizat" },
  customTag: { en: "Your call", ro: "Alegerea ta" },
  customDesc: { en: "Pick individual modules, choose which physical / P-cores cs2.exe may use, set fps_max and the video preset.", ro: "Alegi fiecare modul, nucleele fizice / P-core pe care le poate folosi cs2.exe, fps_max și presetul video." },
  configure: { en: "Configure", ro: "Configurează" },
  hideOptions: { en: "Hide options", ro: "Ascunde opțiunile" },
  applied: { en: "applied", ro: "aplicate" },
  whatChanges: { en: "What exactly changes", ro: "Ce se schimbă exact" },

  // restore
  restoreTitle: { en: "Restore Defaults", ro: "Restaurează setările inițiale" },
  restoreDesc: { en: "– reverts every change, newest first, from", ro: "– anulează fiecare modificare, de la cea mai nouă, din" },
  openBackup: { en: "Open backup folder", ro: "Deschide folderul de backup" },

  // custom panel
  fpsHint: { en: "0 = uncapped. Suggested", ro: "0 = nelimitat. Recomandat" },
  fpsHintRefresh: { en: "2× your {hz} Hz", ro: "2× cei {hz} Hz ai tăi" },
  videoPreset: { en: "Video preset (cs2_video.txt)", ro: "Preset video (cs2_video.txt)" },
  competitive: { en: "Competitive", ro: "Competitiv" },
  maxFps: { en: "Max FPS", ro: "FPS maxim" },
  competitiveDesc: { en: "Boost Player Contrast, Shadows High, MSAA 2x", ro: "Boost Player Contrast, umbre High, MSAA 2x" },
  maxFpsDesc: { en: "Boost Player Contrast, Particles/Shaders/AO Low, CMAA2", ro: "Boost Player Contrast, particule/shadere/AO Low, CMAA2" },
  safety: { en: "Safety", ro: "Siguranță" },
  restorePoint: { en: "Create a System Restore point first", ro: "Creează întâi un punct de restaurare Windows" },
  backupNote: { en: "Every change is also backed up to backup.json.", ro: "Fiecare modificare este salvată și în backup.json." },
  affinityTitle: { en: "cs2.exe CPU affinity", ro: "Afinitate CPU pentru cs2.exe" },
  pOnly: { en: "P-cores only", ro: "Doar P-core" },
  all: { en: "All", ro: "Toate" },
  none: { en: "None", ro: "Niciunul" },
  affinityDesc: { en: "Each tile is one physical core (SMT siblings included). None selected = Windows decides (recommended unless you know you need it).", ro: "Fiecare pătrat este un nucleu fizic (cu firele SMT incluse). Niciunul selectat = decide Windows (recomandat dacă nu știi sigur că ai nevoie)." },
  topologyUnavailable: { en: "CPU topology unavailable", ro: "Topologia CPU nu este disponibilă" },
  badgeApplied: { en: "applied", ro: "aplicat" },
  badgeChanged: { en: "changed", ro: "modificat" },
  badgeReboot: { en: "reboot", ro: "restart" },
  selectedCount: { en: "{n} module(s) selected · unticking an applied module restores its original state", ro: "{n} modul(e) selectate · debifarea unui modul aplicat îl readuce la starea inițială" },
  applyCustom: { en: "Apply Custom", ro: "Aplică Personalizat" },

  // modals
  cancel: { en: "Cancel", ro: "Anulează" },
  done: { en: "Done", ro: "Gata" },
  ok: { en: "OK", ro: "OK" },
  close: { en: "Close", ro: "Închide" },
  error: { en: "Error", ro: "Eroare" },
  rebootBanner: { en: "Restart Windows to finish applying some changes.", ro: "Repornește Windows pentru a finaliza unele modificări." },
  backupLabel: { en: "Backup", ro: "Backup" },
  confirmBasicTitle: { en: "Apply Basic Optimization?", ro: "Aplici Optimizarea de bază?" },
  confirmBasicBody: { en: "Every value is backed up before it is changed. Close CS2 and exit Steam first so config files can be updated.", ro: "Fiecare valoare este salvată înainte de a fi modificată. Închide CS2 și ieși complet din Steam ca fișierele de configurare să poată fi actualizate." },
  confirmFullTitle: { en: "Apply Full Optim?", ro: "Aplici Optimizarea completă?" },
  confirmFullBody: { en: "Also switches Windows visuals to Best Performance (no animations, shadows or transparency), disables SysMain, DiagTrack and Xbox Game Bar/DVR, and applies the Max-FPS video preset. Sign out or restart afterwards. Everything can be reverted with Restore Defaults.", ro: "Trece și efectele vizuale Windows pe Performanță maximă (fără animații, umbre sau transparență), dezactivează SysMain, DiagTrack și Xbox Game Bar/DVR și aplică presetul video Max FPS. Deconectează-te sau repornește după. Totul poate fi anulat cu Restaurează setările inițiale." },
  confirmRestoreTitle: { en: "Restore Defaults?", ro: "Restaurezi setările inițiale?" },
  confirmRestoreBody: { en: "Reverts every recorded change to its original value, newest first. Close CS2 and exit Steam first.", ro: "Readuce fiecare modificare înregistrată la valoarea inițială, de la cea mai nouă. Închide întâi CS2 și Steam." },
  restoreEverything: { en: "Restore everything", ro: "Restaurează tot" },
  busyBasic: { en: "Applying Basic…", ro: "Se aplică Basic…" },
  busyFull: { en: "Applying Full…", ro: "Se aplică Full…" },
  busyCustom: { en: "Applying Custom…", ro: "Se aplică Personalizat…" },
  busyRestore: { en: "Restoring…", ro: "Se restaurează…" },
  busyRescan: { en: "Rescanning…", ro: "Se rescanează…" },
  scanning: { en: "Scanning hardware…", ro: "Se scanează hardware-ul…" },
  couldNotStart: { en: "Could not start", ro: "Pornire eșuată" },
  retry: { en: "Retry", ro: "Reîncearcă" },
  st_applied: { en: "Applied", ro: "Aplicat" },
  st_already_applied: { en: "Already set", ro: "Deja setat" },
  st_reverted: { en: "Restored", ro: "Restaurat" },
  st_skipped: { en: "Skipped", ro: "Omis" },
  st_failed: { en: "Failed", ro: "Eșuat" },

  // info modal headings
  hWhat: { en: "What it does", ro: "Ce face" },
  hMeaning: { en: "What it means for you", ro: "Ce înseamnă pentru tine" },
  hChange: { en: "Exact change", ro: "Modificarea exactă" },
  hRevert: { en: "How it is reverted", ro: "Cum se anulează" },
  hRisk: { en: "Risk / side effects", ro: "Risc / efecte secundare" },
  hWhy: { en: "Why it matters", ro: "De ce contează" },
  hHow: { en: "How to fix it safely", ro: "Cum rezolvi în siguranță" },
  hCaution: { en: "Be careful", ro: "Atenție" },
  hIncluded: { en: "Included modules", ro: "Module incluse" },
  hNotIncluded: { en: "Not touched by this preset", ro: "Neatinse de acest preset" },
  hStatus: { en: "Current status on this PC", ro: "Starea curentă pe acest PC" },
  unavailableHere: { en: "Not available on this PC", ro: "Indisponibil pe acest PC" },
  moreInfo: { en: "More info", ro: "Mai multe informații" },
  noneSelected: { en: "Nothing selected yet. Open Configure and tick the modules you want.", ro: "Nimic selectat încă. Deschide Configurează și bifează modulele dorite." },
  revertDefault: { en: "Restore Defaults (or unticking it in Custom) writes back the exact original values from backup.json; values or keys that did not exist are removed again.", ro: "Restaurează setările inițiale (sau debifarea în Personalizat) scrie înapoi valorile originale exacte din backup.json; valorile sau cheile care nu existau sunt șterse din nou." },
} satisfies Record<string, L>;

export type Key = keyof typeof S;

export function t(k: Key, vars?: Record<string, string | number>): string {
  let s = S[k][current];
  if (vars) for (const [n, v] of Object.entries(vars)) s = s.replace(`{${n}}`, String(v));
  return s;
}
