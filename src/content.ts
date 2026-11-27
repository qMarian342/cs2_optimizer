// Help content shown by the "i" buttons, in English and Romanian.
// Technical "change" strings (registry paths, commands) are identical in both languages.

import type { L } from "./i18n";
import type { Category } from "./types";

export interface ModuleDoc {
  name: L;
  what: L;
  meaning: L;
  change: string;
  revert?: L;
  risk: L;
}

const SP = "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile";

export const CATEGORY_LABEL: Record<Category, L> = {
  power_cpu: { en: "Windows Power & CPU", ro: "Alimentare & CPU Windows" },
  graphics_latency: { en: "Windows Graphics & Latency", ro: "Grafică & latență Windows" },
  visuals_bloat: { en: "Windows Visuals & Bloat", ro: "Aspect Windows & procese inutile" },
  network: { en: "Network Stack", ro: "Rețea" },
  gpu_driver: { en: "GPU Driver", ro: "Driver GPU" },
  cs2_engine: { en: "CS2 Engine", ro: "Motorul CS2" },
};

export const MODULE_DOCS: Record<string, ModuleDoc> = {
  "power.ultimate_plan": {
    name: { en: "Ultimate Performance power plan", ro: "Plan de alimentare Ultimate Performance" },
    what: {
      en: "Creates a copy of Windows' hidden “Ultimate Performance” plan named “CS2 Optimizer Ultimate”, sets the minimum processor state to 100% and activates it.",
      ro: "Creează o copie a planului ascuns „Ultimate Performance” din Windows, numită „CS2 Optimizer Ultimate”, setează starea minimă a procesorului la 100% și o activează.",
    },
    meaning: {
      en: "The CPU stays at full clock speed instead of ramping up from idle, which reduces micro-stutters when the load suddenly spikes (fights, smokes, flashes).",
      ro: "Procesorul rămâne la frecvența maximă în loc să urce din repaus, ceea ce reduce micro-sacadările când sarcina crește brusc (lupte, smoke-uri, flash-uri).",
    },
    change: "powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61\npowercfg -changename <new> \"CS2 Optimizer Ultimate\"\nPROCTHROTTLEMIN (893dee8e-2bef-41e0-89c6-b55d0929964c) = 100 (AC + DC)\npowercfg -setactive <new>",
    revert: { en: "Your previous power plan is re-activated and the “CS2 Optimizer Ultimate” copy is deleted.", ro: "Planul tău anterior este reactivat, iar copia „CS2 Optimizer Ultimate” este ștearsă." },
    risk: { en: "Low. Higher power use and temperatures at idle. On a laptop running on battery it drains faster.", ro: "Scăzut. Consum și temperaturi mai mari în repaus. Pe laptop, pe baterie, se descarcă mai repede." },
  },
  "power.core_parking": {
    name: { en: "Disable CPU core parking", ro: "Dezactivează parcarea nucleelor CPU" },
    what: {
      en: "Sets “Processor performance core parking min cores” to 100% on the active power plan, so Windows never puts CPU cores to sleep.",
      ro: "Setează „Processor performance core parking min cores” la 100% pe planul activ, astfel încât Windows nu mai adoarme niciun nucleu.",
    },
    meaning: {
      en: "Avoids the small delay when a parked core has to wake up as CS2 suddenly needs more threads.",
      ro: "Elimină mica întârziere apărută când un nucleu „parcat” trebuie trezit pentru că CS2 are brusc nevoie de mai multe fire de execuție.",
    },
    change: "powercfg /setacvalueindex scheme_current 54533251-82be-4824-96c1-47b60b740d00 0cc5b647-c1df-4637-891a-dec35c318583 100\npowercfg /setdcvalueindex scheme_current … 100",
    revert: { en: "The exact previous AC and DC values are written back to the same power plan.", ro: "Valorile AC și DC anterioare exacte sunt scrise înapoi pe același plan." },
    risk: { en: "Low. Slightly higher idle power use.", ro: "Scăzut. Consum puțin mai mare în repaus." },
  },
  "cpu.cs2_priority": {
    name: { en: "cs2.exe High CPU priority (IFEO)", ro: "Prioritate CPU ridicată pentru cs2.exe (IFEO)" },
    what: { en: "Tells Windows to start cs2.exe with High CPU priority every time it launches.", ro: "Îi spune lui Windows să pornească cs2.exe cu prioritate CPU „High” de fiecare dată." },
    meaning: {
      en: "When background apps compete for the CPU, CS2 is served first. It is the same idea as -high, but enforced by Windows itself.",
      ro: "Când aplicațiile din fundal concurează pentru procesor, CS2 este servit primul. Aceeași idee ca -high, dar impusă de Windows.",
    },
    change: "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\cs2.exe\\PerfOptions\n  CpuPriorityClass = 3 (DWORD, High)",
    risk: { en: "Low. Discord, OBS or music apps can get slightly less CPU while CS2 runs.", ro: "Scăzut. Discord, OBS sau aplicațiile de muzică pot primi puțin mai puțin CPU cât rulează CS2." },
  },
  "cpu.cs2_affinity": {
    name: { en: "cs2.exe CPU affinity (selected cores)", ro: "Afinitate CPU pentru cs2.exe (nucleele alese)" },
    what: { en: "Restricts cs2.exe to the cores you ticked. The app applies it automatically every time CS2 starts.", ro: "Limitează cs2.exe la nucleele bifate. Aplicația o aplică automat de fiecare dată când pornește CS2." },
    meaning: {
      en: "On Intel hybrid CPUs (12th gen and newer), keeping CS2 on P-cores stops threads from landing on slower E-cores. On regular CPUs it usually does not help, so leave it empty if unsure.",
      ro: "Pe procesoarele Intel hibride (generația 12 și mai noi), ținerea CS2 pe P-core împiedică mutarea firelor pe E-core-urile mai lente. Pe procesoarele obișnuite de obicei nu ajută, așa că las-o goală dacă nu ești sigur.",
    },
    change: "HKLM\\SOFTWARE\\CS2Optimizer\\Runtime\n  AffinityMask = <mask> (QWORD)\nSession watcher → SetProcessAffinityMask(cs2.exe, mask)",
    revert: { en: "The value is removed. The affinity resets the next time CS2 starts.", ro: "Valoarea este ștearsă. Afinitatea revine la normal la următoarea pornire a CS2." },
    risk: {
      en: "Medium if misused: too few cores means lower FPS. The app must stay open (minimized is fine).",
      ro: "Mediu dacă e folosit greșit: prea puține nuclee înseamnă FPS mai mic. Aplicația trebuie să rămână deschisă (minimizată e ok).",
    },
  },
  "gfx.game_mode": {
    name: { en: "Enable Game Mode", ro: "Activează Game Mode" },
    what: { en: "Turns on Windows Game Mode.", ro: "Activează Game Mode din Windows." },
    meaning: {
      en: "While you play, Windows prioritizes the game and holds back Windows Update installs, restarts and some background work.",
      ro: "Cât joci, Windows prioritizează jocul și amână instalările și restarturile Windows Update și o parte din activitatea din fundal.",
    },
    change: "HKCU\\Software\\Microsoft\\GameBar\n  AutoGameModeEnabled = 1\n  AllowAutoGameMode = 1",
    risk: { en: "Very low.", ro: "Foarte scăzut." },
  },
  "gfx.hags": {
    name: { en: "Hardware-accelerated GPU scheduling", ro: "Programare GPU accelerată hardware (HAGS)" },
    what: { en: "Enables Hardware-accelerated GPU scheduling.", ro: "Activează programarea GPU accelerată hardware." },
    meaning: {
      en: "The graphics card manages its own work queue, which can lower latency slightly. Results vary per system, so compare FPS before and after.",
      ro: "Placa video își gestionează singură coada de lucru, ceea ce poate reduce puțin latența. Rezultatele diferă de la sistem la sistem, așa că compară FPS-ul înainte și după.",
    },
    change: "HKLM\\SYSTEM\\CurrentControlSet\\Control\\GraphicsDrivers\n  HwSchMode = 2",
    risk: {
      en: "Low. Requires a restart. On older GPUs or drivers it has no effect. If you notice stutter, revert it.",
      ro: "Scăzut. Necesită restart. Pe plăci video sau drivere mai vechi nu are efect. Dacă observi sacadări, anulează-l.",
    },
  },
  "gfx.fso_cs2": {
    name: { en: "Disable Fullscreen Optimizations (cs2.exe)", ro: "Dezactivează Fullscreen Optimizations (cs2.exe)" },
    what: { en: "Turns off Windows “Fullscreen Optimizations” for cs2.exe only.", ro: "Dezactivează „Fullscreen Optimizations” din Windows doar pentru cs2.exe." },
    meaning: {
      en: "Forces classic exclusive fullscreen. Some players get steadier frame pacing and input; on modern Windows the difference is often small.",
      ro: "Forțează modul clasic fullscreen exclusiv. Unii jucători obțin cadre și input mai constante; pe Windows modern diferența e adesea mică.",
    },
    change: "HKCU\\Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Layers\n  \"<path>\\cs2.exe\" = \"~ DISABLEDXMAXIMIZEDWINDOWEDMODE\"\n  (merged with any flags already set)",
    risk: { en: "Very low. Alt-Tab can be a little slower.", ro: "Foarte scăzut. Alt-Tab poate fi puțin mai lent." },
  },
  "latency.timer_resolution": {
    name: { en: "0.5 ms timer resolution while CS2 runs", ro: "Rezoluție timer de 0,5 ms cât rulează CS2" },
    what: {
      en: "Raises the Windows system timer to 0.5 ms only while CS2 is running, and lets that request apply system-wide on Windows 11.",
      ro: "Crește precizia timerului Windows la 0,5 ms doar cât rulează CS2 și permite aplicarea ei la nivel de sistem pe Windows 11.",
    },
    meaning: {
      en: "Waiting and frame limiting become more precise, giving steadier frame times, especially with fps_max. It is released automatically when CS2 closes.",
      ro: "Așteptările și limitarea cadrelor devin mai precise, deci timpi de cadru mai stabili, mai ales cu fps_max. Se eliberează automat când închizi CS2.",
    },
    change: "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\kernel\n  GlobalTimerResolutionRequests = 1\nHKLM\\SOFTWARE\\CS2Optimizer\\Runtime\n  TimerResolution = 1\nNtSetTimerResolution(5000 = 0.5 ms) while cs2.exe runs",
    risk: {
      en: "Low. Slightly more CPU wake-ups and power use while playing. The global part needs a restart; the app must stay open.",
      ro: "Scăzut. Puțin mai multe treziri ale CPU și consum mai mare cât joci. Partea globală necesită restart; aplicația trebuie să rămână deschisă.",
    },
  },
  "latency.mmcss": {
    name: { en: "MMCSS gaming priority", ro: "Prioritate MMCSS pentru jocuri" },
    what: { en: "Raises the Windows multimedia scheduler priority for games.", ro: "Crește prioritatea jocurilor în planificatorul multimedia din Windows." },
    meaning: {
      en: "Windows reserves less CPU time for background multimedia tasks and gives game threads higher CPU, GPU and disk priority.",
      ro: "Windows rezervă mai puțin timp CPU pentru sarcinile multimedia din fundal și dă firelor jocului prioritate mai mare la CPU, GPU și disc.",
    },
    change: `${SP}\n  SystemResponsiveness = 0\n${SP}\\Tasks\\Games\n  GPU Priority = 8\n  Priority = 6\n  Scheduling Category = "High"\n  SFIO Priority = "High"`,
    risk: { en: "Low. Background music or streaming apps may get slightly lower priority.", ro: "Scăzut. Muzica sau aplicațiile de streaming din fundal pot primi prioritate puțin mai mică." },
  },
  "mem.compression": {
    name: { en: "Disable memory compression (≥16 GB RAM)", ro: "Dezactivează compresia memoriei (≥16 GB RAM)" },
    what: { en: "Turns off Windows memory compression. Offered only with 16 GB of RAM or more.", ro: "Dezactivează compresia memoriei din Windows. Disponibil doar cu minim 16 GB RAM." },
    meaning: {
      en: "Windows stops spending CPU time compressing RAM pages. With enough RAM you rarely need compression.",
      ro: "Windows nu mai consumă timp CPU comprimând pagini de memorie. Cu suficient RAM rareori ai nevoie de compresie.",
    },
    change: "PowerShell: Disable-MMAgent -MemoryCompression",
    revert: { en: "Enable-MMAgent -MemoryCompression is run, but only if compression was on before.", ro: "Se rulează Enable-MMAgent -MemoryCompression, doar dacă compresia era activă înainte." },
    risk: {
      en: "Low with 16 GB+. If you often run out of RAM, Windows pages to disk more. Requires a restart.",
      ro: "Scăzut cu 16 GB+. Dacă rămâi des fără RAM, Windows folosește mai mult discul. Necesită restart.",
    },
  },
  "visual.best_performance": {
    name: { en: "Visual effects: Best Performance", ro: "Efecte vizuale: Performanță maximă" },
    what: {
      en: "Switches Windows visual effects to Best Performance: no window animations, shadows or transparency. Font smoothing stays on.",
      ro: "Trece efectele vizuale Windows pe Performanță maximă: fără animații de ferestre, umbre sau transparență. Netezirea fonturilor rămâne activă.",
    },
    meaning: {
      en: "Less work for the desktop compositor; Windows looks flatter and feels snappier. CS2's own graphics are not affected.",
      ro: "Mai puțină muncă pentru compozitorul desktop; Windows arată mai simplu și răspunde mai rapid. Grafica din CS2 nu este afectată.",
    },
    change: "HKCU\\…\\Explorer\\VisualEffects  VisualFXSetting = 2\nHKCU\\Control Panel\\Desktop  UserPreferencesMask = 90 12 03 80 10 00 00 00\nHKCU\\Control Panel\\Desktop\\WindowMetrics  MinAnimate = \"0\"\nHKCU\\…\\Explorer\\Advanced  TaskbarAnimations = 0, ListviewShadow = 0, ListviewAlphaSelect = 0\nHKCU\\…\\Themes\\Personalize  EnableTransparency = 0",
    risk: { en: "Cosmetic only. Sign out or restart to see the full effect.", ro: "Doar estetic. Deconectează-te sau repornește pentru efectul complet." },
  },
  "bloat.services": {
    name: { en: "Disable SysMain & DiagTrack", ro: "Dezactivează SysMain și DiagTrack" },
    what: { en: "Disables the SysMain (Superfetch) and DiagTrack (telemetry) services.", ro: "Dezactivează serviciile SysMain (Superfetch) și DiagTrack (telemetrie)." },
    meaning: {
      en: "Less background disk and CPU activity and fewer telemetry uploads. On an SSD, SysMain's benefit is small anyway.",
      ro: "Mai puțină activitate de disc și CPU în fundal și mai puține date de telemetrie trimise. Pe SSD, beneficiul SysMain oricum e mic.",
    },
    change: "sc config SysMain start= disabled   (+ Stop-Service)\nsc config DiagTrack start= disabled (+ Stop-Service)",
    revert: { en: "Each service gets its original start type back and is started again if it was running.", ro: "Fiecare serviciu primește înapoi tipul de pornire inițial și este repornit dacă rula." },
    risk: {
      en: "Low. Apps may launch slightly slower from a hard disk (HDD). Memory compression also depends on SysMain.",
      ro: "Scăzut. Aplicațiile pot porni puțin mai lent de pe hard disk (HDD). Compresia memoriei depinde și ea de SysMain.",
    },
  },
  "bloat.xbox_gamebar": {
    name: { en: "Disable Xbox Game Bar & Game DVR", ro: "Dezactivează Xbox Game Bar și Game DVR" },
    what: {
      en: "Turns off Xbox Game Bar (Win+G), background recording (Game DVR) and the Xbox Live sign-in, cloud-save and networking services.",
      ro: "Dezactivează Xbox Game Bar (Win+G), înregistrarea în fundal (Game DVR) și serviciile Xbox Live de autentificare, salvare în cloud și rețea.",
    },
    meaning: {
      en: "Removes an overlay and background capture that can cost FPS. Xbox controllers keep working (XboxGipSvc is not touched).",
      ro: "Elimină un overlay și o înregistrare în fundal care pot costa FPS. Controllerele Xbox funcționează în continuare (XboxGipSvc nu este atins).",
    },
    change: "HKCU\\System\\GameConfigStore  GameDVR_Enabled = 0\nHKCU\\…\\CurrentVersion\\GameDVR  AppCaptureEnabled = 0\nHKCU\\Software\\Microsoft\\GameBar  UseNexusForGameBarEnabled = 0\nHKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\GameDVR  AllowGameDVR = 0\nServices → Disabled: XblAuthManager, XblGameSave, XboxNetApiSvc",
    risk: {
      en: "Low. The Xbox app and Game Pass games may fail to sign in or cloud-save until you restore this.",
      ro: "Scăzut. Aplicația Xbox și jocurile Game Pass s-ar putea să nu se conecteze sau să nu salveze în cloud până restaurezi.",
    },
  },
  "net.nagle": {
    name: { en: "Disable Nagle's algorithm", ro: "Dezactivează algoritmul Nagle" },
    what: { en: "Disables Nagle's algorithm (TCP packet batching) on every connected network adapter.", ro: "Dezactivează algoritmul Nagle (gruparea pachetelor TCP) pe fiecare adaptor de rețea conectat." },
    meaning: {
      en: "TCP packets are sent immediately instead of being grouped. CS2 gameplay uses UDP, so the in-game effect is minimal; it mostly affects Steam, voice and browser traffic.",
      ro: "Pachetele TCP sunt trimise imediat în loc să fie grupate. Jocul CS2 folosește UDP, deci efectul în joc e minim; afectează mai ales traficul Steam, voce și browser.",
    },
    change: "HKLM\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces\\{adapter}\n  TcpAckFrequency = 1\n  TCPNoDelay = 1",
    risk: { en: "Very low. Slightly more small packets on the network.", ro: "Foarte scăzut. Puțin mai multe pachete mici în rețea." },
  },
  "net.throttling": {
    name: { en: "Disable network throttling", ro: "Dezactivează limitarea rețelei" },
    what: { en: "Removes Windows' network throttling for multimedia.", ro: "Elimină limitarea rețelei aplicată de Windows pentru multimedia." },
    meaning: {
      en: "Windows normally limits network packet processing while media is playing to protect audio. This lifts that limit.",
      ro: "Windows limitează în mod normal procesarea pachetelor de rețea când rulează conținut media, ca să protejeze sunetul. Asta elimină limita.",
    },
    change: `${SP}\n  NetworkThrottlingIndex = 0xFFFFFFFF`,
    risk: { en: "Very low. A restart is recommended.", ro: "Foarte scăzut. Se recomandă restart." },
  },
  "gpu.preference": {
    name: { en: "High-performance GPU for cs2.exe", ro: "GPU de performanță pentru cs2.exe" },
    what: { en: "Tells Windows to always run cs2.exe on the high-performance (dedicated) graphics card.", ro: "Îi spune lui Windows să ruleze mereu cs2.exe pe placa video dedicată (de performanță)." },
    meaning: {
      en: "Mainly matters on laptops and PCs with both integrated and dedicated graphics: it stops CS2 from running on the weak integrated GPU.",
      ro: "Contează mai ales pe laptopuri și PC-uri cu placă video integrată și dedicată: împiedică rularea CS2 pe placa integrată, mai slabă.",
    },
    change: "HKCU\\Software\\Microsoft\\DirectX\\UserGpuPreferences\n  \"<path>\\cs2.exe\" = \"GpuPreference=2;\"",
    risk: { en: "Very low.", ro: "Foarte scăzut." },
  },
  "cs2.autoexec": {
    name: { en: "CS2 autoexec.cfg", ro: "autoexec.cfg pentru CS2" },
    what: { en: "Adds a marked block to CS2's autoexec.cfg. Your own lines stay untouched.", ro: "Adaugă un bloc marcat în autoexec.cfg al CS2. Liniile tale rămân neatinse." },
    meaning: {
      en: "CS2 runs these commands at start: lower-latency frame sleep timing, interpolation ratio 1, a minimal sound buffer, and your fps_max.",
      ro: "CS2 rulează aceste comenzi la pornire: sincronizare a cadrelor cu latență mai mică, raport de interpolare 1, buffer de sunet minim și fps_max-ul tău.",
    },
    change: "…\\game\\csgo\\cfg\\autoexec.cfg  (between // >>> CS2 Optimizer markers)\n  engine_low_latency_sleep_after_client_tick \"true\"\n  cl_interp_ratio \"1\"\n  snd_mixahead \"0.001\"\n  fps_max \"<N>\"",
    revert: { en: "The original file is copied back, or deleted if it did not exist before.", ro: "Fișierul original este copiat înapoi sau șters dacă nu exista înainte." },
    risk: {
      en: "Low. A very small snd_mixahead can cause sound crackling on some setups; revert if so. Commands your CS2 version doesn't know are simply ignored.",
      ro: "Scăzut. Un snd_mixahead foarte mic poate produce pârâituri la sunet pe unele sisteme; anulează dacă se întâmplă. Comenzile necunoscute de versiunea ta de CS2 sunt ignorate.",
    },
  },
  "cs2.video": {
    name: { en: "CS2 video settings (cs2_video.txt)", ro: "Setări video CS2 (cs2_video.txt)" },
    what: { en: "Edits a few lines in CS2's video settings file. Resolution and everything else stay as they are.", ro: "Modifică câteva linii din fișierul de setări video al CS2. Rezoluția și restul rămân la fel." },
    meaning: {
      en: "Competitive keeps visibility high (Boost Player Contrast, High shadows so you see enemy shadows, MSAA 2x). Max FPS lowers effects that cost frames but don't help you see enemies.",
      ro: "Competitiv păstrează vizibilitatea (Boost Player Contrast, umbre High ca să vezi umbrele inamicilor, MSAA 2x). Max FPS reduce efectele care costă cadre dar nu te ajută să vezi inamicii.",
    },
    change: "userdata\\<id>\\730\\local\\cfg\\cs2_video.txt\n  always: r_player_visibility_mode 1, r_low_latency 1\n  Competitive: videocfg_shadow_quality 2, msaa_samples 2, r_csgo_cmaa_enable 0\n  Max FPS: videocfg_particle_detail 0, shaderquality 0, videocfg_ao_detail 0, msaa_samples 0, r_csgo_cmaa_enable 1",
    revert: { en: "The original file is copied back.", ro: "Fișierul original este copiat înapoi." },
    risk: { en: "Low. CS2 must be closed while applying, otherwise it overwrites the file on exit.", ro: "Scăzut. CS2 trebuie să fie închis la aplicare, altfel suprascrie fișierul la ieșire." },
  },
  "cs2.launch_options": {
    name: { en: "CS2 launch options", ro: "Opțiuni de lansare CS2" },
    what: { en: "Adds -high -threads <physical cores> +exec autoexec to CS2's Steam launch options. Your existing options are kept.", ro: "Adaugă -high -threads <nuclee fizice> +exec autoexec la opțiunile de lansare CS2 din Steam. Opțiunile tale existente rămân." },
    meaning: {
      en: "-high starts CS2 at high priority, -threads sets the number of worker threads, and +exec autoexec makes sure your autoexec is loaded.",
      ro: "-high pornește CS2 cu prioritate ridicată, -threads setează numărul de fire de lucru, iar +exec autoexec se asigură că autoexec-ul tău se încarcă.",
    },
    change: "userdata\\<id>\\config\\localconfig.vdf\n  UserLocalConfigStore › Software › Valve › Steam › apps › 730 › LaunchOptions",
    revert: { en: "The original localconfig.vdf is copied back.", ro: "Fișierul localconfig.vdf original este copiat înapoi." },
    risk: {
      en: "Low. Steam must be fully closed. If -threads lowers your FPS, remove it in Steam → CS2 → Properties → Launch options.",
      ro: "Scăzut. Steam trebuie închis complet. Dacă -threads îți scade FPS-ul, șterge-l în Steam → CS2 → Proprietăți → Opțiuni de lansare.",
    },
  },
};

// ------------------------------------------------------------------ notices

export type NoticeId =
  | "xmp_off" | "rebar_off" | "not_admin" | "cs2_missing" | "wmi_failed"
  | "reboot" | "steam_running" | "cs2_running" | "cs2_cfg_missing" | "restore_point" | "preview";

export interface NoticeDoc {
  title: L;
  why: L;
  steps: { en: string[]; ro: string[] };
  caution?: L;
}

export const NOTICES: Record<NoticeId, NoticeDoc> = {
  xmp_off: {
    title: { en: "Enable XMP / EXPO (RAM speed)", ro: "Activează XMP / EXPO (viteza RAM)" },
    why: {
      en: "Your RAM runs at its safe default (JEDEC) speed instead of the speed it is sold at. CS2 is very sensitive to memory speed: enabling the profile often improves 1% low FPS by 10–25%.",
      ro: "Memoria RAM rulează la viteza implicită sigură (JEDEC), nu la viteza cu care a fost vândută. CS2 este foarte sensibil la viteza memoriei: activarea profilului crește des FPS-ul 1% low cu 10–25%.",
    },
    steps: {
      en: [
        "Optional but recommended: update your motherboard BIOS first (manufacturer's website). Newer BIOS versions handle memory profiles better.",
        "Restart the PC and press Del (or F2) repeatedly to enter the BIOS.",
        "Find the memory profile option: ASUS “AI Overclock Tuner → XMP I/EXPO I”, MSI “A-XMP / EXPO”, Gigabyte “Extreme Memory Profile (X.M.P.)”, ASRock “DRAM Profile → XMP/EXPO”. AMD boards may call it DOCP.",
        "Select Profile 1. Do NOT change voltages or timings by hand.",
        "Press F10 to save and exit. The first boot with DDR5 can take 1–3 minutes of black screen while memory trains — wait, don't power off.",
        "Check in Task Manager → Performance → Memory that “Speed” now shows the rated value, then click Rescan here.",
        "Test stability: play a few matches or run a memory test (e.g. TestMem5 or MemTest86) for 30 minutes.",
      ],
      ro: [
        "Opțional dar recomandat: actualizează întâi BIOS-ul plăcii de bază (de pe site-ul producătorului). Versiunile noi gestionează mai bine profilurile de memorie.",
        "Repornește PC-ul și apasă repetat Del (sau F2) ca să intri în BIOS.",
        "Caută opțiunea profilului de memorie: ASUS „AI Overclock Tuner → XMP I/EXPO I”, MSI „A-XMP / EXPO”, Gigabyte „Extreme Memory Profile (X.M.P.)”, ASRock „DRAM Profile → XMP/EXPO”. Pe plăcile AMD poate apărea ca DOCP.",
        "Alege Profile 1. NU modifica manual tensiuni sau timpi.",
        "Apasă F10 pentru salvare și ieșire. Prima pornire cu DDR5 poate avea 1–3 minute de ecran negru cât se antrenează memoria — așteaptă, nu opri PC-ul.",
        "Verifică în Task Manager → Performanță → Memorie că „Viteză” arată valoarea nominală, apoi apasă Rescanează aici.",
        "Testează stabilitatea: joacă câteva meciuri sau rulează un test de memorie (ex. TestMem5 sau MemTest86) 30 de minute.",
      ],
    },
    caution: {
      en: "If the PC does not boot or crashes after enabling it: most boards revert automatically after 3 failed boots. Otherwise clear CMOS (button on the back panel or the CLR_CMOS jumper — see your manual) and try Profile 2 or a slightly lower speed.",
      ro: "Dacă PC-ul nu pornește sau dă erori după activare: majoritatea plăcilor revin automat după 3 porniri eșuate. Altfel resetează CMOS (butonul din spate sau jumperul CLR_CMOS — vezi manualul) și încearcă Profile 2 sau o viteză puțin mai mică.",
    },
  },
  rebar_off: {
    title: { en: "Enable Resizable BAR", ro: "Activează Resizable BAR" },
    why: {
      en: "Resizable BAR lets the CPU access the whole GPU memory at once instead of in 256 MB pieces. Gains in CS2 are usually small (0–5%), so this is optional.",
      ro: "Resizable BAR permite procesorului să acceseze toată memoria plăcii video deodată, nu în bucăți de 256 MB. Câștigul în CS2 este de obicei mic (0–5%), deci e opțional.",
    },
    steps: {
      en: [
        "Check support: NVIDIA RTX 30-series or newer, AMD RX 6000 or newer, Intel Arc, plus a recent motherboard/BIOS.",
        "IMPORTANT — before touching CSM: press Win+R, type msinfo32 and check that “BIOS Mode” says UEFI. If it says Legacy, STOP here: disabling CSM would make Windows unbootable.",
        "Enter the BIOS (Del/F2 at startup).",
        "Enable “Above 4G Decoding”.",
        "Enable “Re-Size BAR Support” (set to Enabled or Auto).",
        "Disable CSM (Compatibility Support Module) only if msinfo32 showed UEFI.",
        "Save with F10. In Windows, confirm in NVIDIA Control Panel → System Information (“Resizable BAR: Yes”) or AMD Software (“Smart Access Memory: Enabled”), then click Rescan.",
      ],
      ro: [
        "Verifică compatibilitatea: NVIDIA RTX seria 30 sau mai nouă, AMD RX 6000 sau mai nouă, Intel Arc, plus o placă de bază/BIOS recent.",
        "IMPORTANT — înainte să atingi CSM: apasă Win+R, scrie msinfo32 și verifică dacă „Mod BIOS” este UEFI. Dacă scrie Legacy, OPREȘTE-TE: dezactivarea CSM ar face Windows să nu mai pornească.",
        "Intră în BIOS (Del/F2 la pornire).",
        "Activează „Above 4G Decoding”.",
        "Activează „Re-Size BAR Support” (Enabled sau Auto).",
        "Dezactivează CSM (Compatibility Support Module) doar dacă msinfo32 a arătat UEFI.",
        "Salvează cu F10. În Windows, confirmă în NVIDIA Control Panel → Informații sistem („Resizable BAR: Yes”) sau AMD Software („Smart Access Memory: Enabled”), apoi apasă Rescanează.",
      ],
    },
    caution: {
      en: "If Windows does not boot after disabling CSM, go back into the BIOS and enable CSM again — nothing is lost. Some RTX 30 cards also need a GPU VBIOS update from the card maker.",
      ro: "Dacă Windows nu pornește după dezactivarea CSM, intră din nou în BIOS și reactivează CSM — nu se pierde nimic. Unele plăci RTX 30 necesită și o actualizare VBIOS de la producătorul plăcii.",
    },
  },
  not_admin: {
    title: { en: "Run as Administrator", ro: "Rulează ca Administrator" },
    why: {
      en: "Most settings live in protected parts of Windows (HKLM registry, services, power plans). Without admin rights nothing can be changed, so every apply is blocked.",
      ro: "Majoritatea setărilor sunt în zone protejate din Windows (registrul HKLM, servicii, planuri de alimentare). Fără drepturi de administrator nu se poate modifica nimic, deci orice aplicare este blocată.",
    },
    steps: {
      en: [
        "Close this app.",
        "Right-click CS2 Optimizer → “Run as administrator”.",
        "Click “Yes” on the blue UAC prompt.",
        "If no prompt appears, make sure you are signed in to a Windows account that is an administrator.",
      ],
      ro: [
        "Închide aplicația.",
        "Click dreapta pe CS2 Optimizer → „Executare ca administrator”.",
        "Apasă „Da” în fereastra albastră UAC.",
        "Dacă nu apare fereastra, verifică dacă ești conectat cu un cont Windows de administrator.",
      ],
    },
    caution: {
      en: "Never disable UAC to “fix” this — it lowers the security of the whole PC.",
      ro: "Nu dezactiva niciodată UAC ca să „rezolvi” asta — scade securitatea întregului PC.",
    },
  },
  cs2_missing: {
    title: { en: "CS2 installation not found", ro: "Instalarea CS2 nu a fost găsită" },
    why: {
      en: "The CS2 Engine modules (autoexec, video settings, launch options) and per-game Windows tweaks need to know where cs2.exe is. Everything else still works.",
      ro: "Modulele CS2 (autoexec, setări video, opțiuni de lansare) și setările Windows specifice jocului trebuie să știe unde este cs2.exe. Restul funcționează normal.",
    },
    steps: {
      en: [
        "Make sure Counter-Strike 2 is installed through Steam.",
        "If it is on another drive, check that the drive is added in Steam → Settings → Storage.",
        "Start CS2 once and reach the main menu (this also creates cs2_video.txt), then quit.",
        "Click Rescan.",
      ],
      ro: [
        "Asigură-te că Counter-Strike 2 este instalat prin Steam.",
        "Dacă e pe alt disc, verifică dacă discul este adăugat în Steam → Setări → Stocare.",
        "Pornește CS2 o dată până la meniul principal (asta creează și cs2_video.txt), apoi ieși.",
        "Apasă Rescanează.",
      ],
    },
  },
  wmi_failed: {
    title: { en: "Hardware scan problem (WMI)", ro: "Problemă la scanarea hardware (WMI)" },
    why: {
      en: "Windows Management Instrumentation (WMI) did not answer, so RAM/GPU details may be missing. Optimizations still work.",
      ro: "Windows Management Instrumentation (WMI) nu a răspuns, deci detaliile RAM/GPU pot lipsi. Optimizările funcționează în continuare.",
    },
    steps: {
      en: [
        "Click Rescan — WMI is sometimes slow right after boot.",
        "Restart the PC and try again.",
        "Still failing: open Command Prompt as administrator and run  winmgmt /verifyrepository  — it only checks, it changes nothing.",
      ],
      ro: [
        "Apasă Rescanează — WMI este uneori lent imediat după pornire.",
        "Repornește PC-ul și încearcă din nou.",
        "Tot nu merge: deschide Command Prompt ca administrator și rulează  winmgmt /verifyrepository  — doar verifică, nu modifică nimic.",
      ],
    },
    caution: {
      en: "Do not run “winmgmt /resetrepository” unless the verify step reports corruption.",
      ro: "Nu rula „winmgmt /resetrepository” decât dacă verificarea raportează coruperea.",
    },
  },
  reboot: {
    title: { en: "Restart needed", ro: "Este necesar un restart" },
    why: {
      en: "Some settings (HAGS, timer, memory compression, services, network, visual effects) are only read by Windows at startup or sign-in.",
      ro: "Unele setări (HAGS, timer, compresia memoriei, servicii, rețea, efecte vizuale) sunt citite de Windows doar la pornire sau la conectare.",
    },
    steps: {
      en: ["Save your work.", "Restart Windows (Start → Power → Restart).", "Open the app again and check the cards show the modules as applied."],
      ro: ["Salvează-ți lucrul.", "Repornește Windows (Start → Alimentare → Repornire).", "Deschide din nou aplicația și verifică dacă modulele apar ca aplicate."],
    },
  },
  steam_running: {
    title: { en: "Close Steam completely", ro: "Închide complet Steam" },
    why: {
      en: "Steam keeps launch options in memory and writes them back when it exits, which would erase our change.",
      ro: "Steam ține opțiunile de lansare în memorie și le scrie înapoi la ieșire, ceea ce ar șterge modificarea noastră.",
    },
    steps: {
      en: ["Right-click the Steam icon in the system tray (next to the clock).", "Choose “Exit Steam” — closing the window is not enough.", "Wait a few seconds, then apply again.", "Start Steam afterwards."],
      ro: ["Click dreapta pe iconița Steam din tray (lângă ceas).", "Alege „Exit Steam” — închiderea ferestrei nu este suficientă.", "Așteaptă câteva secunde, apoi aplică din nou.", "Pornește Steam după."],
    },
  },
  cs2_running: {
    title: { en: "Close CS2 first", ro: "Închide întâi CS2" },
    why: {
      en: "CS2 saves its config files when it exits, overwriting any change made while it was running.",
      ro: "CS2 își salvează fișierele de configurare la ieșire, suprascriind orice modificare făcută cât rula.",
    },
    steps: {
      en: ["Quit CS2 from the main menu (Quit).", "Wait until cs2.exe disappears from Task Manager.", "Apply again."],
      ro: ["Ieși din CS2 din meniul principal (Quit).", "Așteaptă până dispare cs2.exe din Task Manager.", "Aplică din nou."],
    },
  },
  cs2_cfg_missing: {
    title: { en: "cs2_video.txt not created yet", ro: "cs2_video.txt nu a fost creat încă" },
    why: {
      en: "CS2 creates its video settings file the first time it starts. Until then there is nothing to edit.",
      ro: "CS2 creează fișierul de setări video la prima pornire. Până atunci nu există nimic de modificat.",
    },
    steps: {
      en: ["Start CS2 and wait for the main menu.", "Quit CS2.", "Click Rescan, then apply again."],
      ro: ["Pornește CS2 și așteaptă meniul principal.", "Ieși din CS2.", "Apasă Rescanează, apoi aplică din nou."],
    },
  },
  restore_point: {
    title: { en: "System Restore point", ro: "Punct de restaurare Windows" },
    why: {
      en: "A restore point is an extra safety net on top of backup.json. Windows creates at most one every 24 hours and only if System Protection is on.",
      ro: "Un punct de restaurare este o plasă de siguranță în plus față de backup.json. Windows creează cel mult unul la 24 de ore și doar dacă System Protection este activ.",
    },
    steps: {
      en: [
        "Press Win+R, type  SystemPropertiesProtection  and press Enter.",
        "Select drive C: → Configure → “Turn on system protection”, set 3–5% disk space, OK.",
        "Optional: click “Create…” to make a restore point by hand right now.",
      ],
      ro: [
        "Apasă Win+R, scrie  SystemPropertiesProtection  și apasă Enter.",
        "Selectează discul C: → Configurare → „Activare protecție sistem”, setează 3–5% spațiu, OK.",
        "Opțional: apasă „Creare…” ca să faci manual un punct de restaurare acum.",
      ],
    },
    caution: {
      en: "Not having a restore point is not dangerous: every change is still recorded in backup.json and undone by Restore Defaults.",
      ro: "Lipsa unui punct de restaurare nu este periculoasă: fiecare modificare este înregistrată în backup.json și anulată de Restaurează setările inițiale.",
    },
  },
  preview: {
    title: { en: "Preview mode", ro: "Mod previzualizare" },
    why: { en: "The UI is open in a normal browser, so it shows sample data and cannot change anything.", ro: "Interfața este deschisă într-un browser obișnuit, deci arată date de test și nu poate modifica nimic." },
    steps: { en: ["Run the built CS2 Optimizer exe for real changes."], ro: ["Rulează exe-ul CS2 Optimizer compilat pentru modificări reale."] },
  },
};

// ------------------------------------------------------------------ status chips & fields

export interface SimpleDoc {
  title: L;
  body: L;
  extra?: L;
}

export const CHIP_DOCS: Record<"ram" | "cpu" | "gpu" | "rebar", SimpleDoc> = {
  ram: {
    title: { en: "RAM", ro: "Memorie RAM" },
    body: {
      en: "Total memory, type (DDR4/DDR5) and the speed it is running at right now, in MT/s. “XMP/EXPO on” means the memory runs at its advertised speed; “off” means the slower safe default.",
      ro: "Memoria totală, tipul (DDR4/DDR5) și viteza la care rulează acum, în MT/s. „XMP/EXPO activ” înseamnă că memoria rulează la viteza din specificații; „inactiv” înseamnă viteza implicită, mai lentă.",
    },
    extra: {
      en: "Detection compares the running speed with the speed encoded in the kit's part number and the JEDEC base speeds. It is read-only — the app never changes BIOS settings.",
      ro: "Detecția compară viteza curentă cu viteza din codul modulului și cu vitezele JEDEC de bază. Este doar citire — aplicația nu modifică niciodată setări din BIOS.",
    },
  },
  cpu: {
    title: { en: "CPU topology", ro: "Topologie CPU" },
    body: {
      en: "Physical cores and threads. On Intel 12th gen and newer, P (performance) and E (efficiency) cores are shown separately. Physical cores are used for -threads and the affinity picker.",
      ro: "Nucleele fizice și firele de execuție. Pe Intel generația 12 și mai noi, nucleele P (performanță) și E (eficiență) sunt afișate separat. Nucleele fizice sunt folosite pentru -threads și selectorul de afinitate.",
    },
  },
  gpu: {
    title: { en: "Graphics card", ro: "Placa video" },
    body: {
      en: "The dedicated GPU that CS2 should use, its vendor, and the current monitor refresh rate. The refresh rate is used to suggest fps_max.",
      ro: "Placa video dedicată pe care ar trebui să o folosească CS2, producătorul și rata de refresh curentă a monitorului. Rata de refresh este folosită pentru a sugera fps_max.",
    },
  },
  rebar: {
    title: { en: "Resizable BAR", ro: "Resizable BAR" },
    body: {
      en: "Whether the CPU can map the full GPU memory at once. Detected from the size of the GPU's PCI memory window (larger than 256 MB = enabled).",
      ro: "Dacă procesorul poate accesa toată memoria plăcii video deodată. Detectat după dimensiunea ferestrei de memorie PCI a plăcii (peste 256 MB = activ).",
    },
  },
};

export const FIELD_DOCS: Record<"fps" | "preset" | "safety" | "affinity" | "restore", SimpleDoc> = {
  fps: {
    title: { en: "fps_max", ro: "fps_max" },
    body: {
      en: "The frame-rate cap written to autoexec.cfg. A cap slightly above what your PC can hold steadily gives more consistent frame times and input feel than uncapped. 0 means uncapped.",
      ro: "Limita de cadre scrisă în autoexec.cfg. O limită puțin peste ce poate menține stabil PC-ul tău oferă timpi de cadru și o senzație la input mai constante decât fără limită. 0 înseamnă nelimitat.",
    },
    extra: {
      en: "The suggestion is 2× your refresh rate, kept between 200 and 500. If your FPS often drops far below the cap, lower it.",
      ro: "Sugestia este 2× rata de refresh, între 200 și 500. Dacă FPS-ul scade des mult sub limită, coboar-o.",
    },
  },
  preset: {
    title: { en: "Video preset", ro: "Preset video" },
    body: {
      en: "Competitive keeps everything that helps you spot enemies (High shadows, MSAA 2x, Boost Player Contrast). Max FPS lowers particles, shaders and ambient occlusion and uses the cheaper CMAA2 anti-aliasing.",
      ro: "Competitiv păstrează tot ce te ajută să vezi inamicii (umbre High, MSAA 2x, Boost Player Contrast). Max FPS scade particulele, shaderele și ambient occlusion și folosește anti-aliasing-ul CMAA2, mai ieftin.",
    },
    extra: { en: "Resolution, aspect ratio and brightness are never changed.", ro: "Rezoluția, raportul de aspect și luminozitatea nu sunt modificate niciodată." },
  },
  safety: {
    title: { en: "Safety", ro: "Siguranță" },
    body: {
      en: "Before the very first change, the app can ask Windows to create a System Restore point. Independently of that, every value is saved to backup.json before it is changed, and Restore Defaults puts it back.",
      ro: "Înainte de prima modificare, aplicația poate cere Windows să creeze un punct de restaurare. Independent de asta, fiecare valoare este salvată în backup.json înainte de modificare, iar Restaurează setările inițiale o pune înapoi.",
    },
  },
  affinity: {
    title: { en: "CPU affinity", ro: "Afinitate CPU" },
    body: {
      en: "Choose which physical cores cs2.exe may run on. Each tile is one physical core with its SMT/Hyper-Threading sibling. Leave everything empty to let Windows decide — that is best for most PCs.",
      ro: "Alegi pe ce nuclee fizice poate rula cs2.exe. Fiecare pătrat este un nucleu fizic cu firul său SMT/Hyper-Threading. Lasă totul gol ca să decidă Windows — e cel mai bine pentru majoritatea PC-urilor.",
    },
    extra: {
      en: "Useful mainly on Intel hybrid CPUs: “P-cores only” keeps CS2 off the slower E-cores. Never select fewer than 4 cores.",
      ro: "Util mai ales pe procesoarele Intel hibride: „Doar P-core” ține CS2 departe de E-core-urile mai lente. Nu selecta niciodată mai puțin de 4 nuclee.",
    },
  },
  restore: {
    title: { en: "Restore Defaults", ro: "Restaurează setările inițiale" },
    body: {
      en: "Undoes every change the app has made, newest first: registry values get their original data back (or are deleted if they did not exist), services get their original start type, your previous power plan is re-activated, and original config files are copied back.",
      ro: "Anulează fiecare modificare făcută de aplicație, de la cea mai nouă: valorile din registru primesc datele originale (sau sunt șterse dacă nu existau), serviciile primesc tipul de pornire inițial, planul de alimentare anterior este reactivat, iar fișierele de configurare originale sunt copiate înapoi.",
    },
    extra: {
      en: "Close CS2 and Steam first. Restart Windows afterwards so everything is reloaded. The backup file is in C:\\ProgramData\\CS2Optimizer.",
      ro: "Închide întâi CS2 și Steam. Repornește Windows după, ca totul să fie reîncărcat. Fișierul de backup este în C:\\ProgramData\\CS2Optimizer.",
    },
  },
};

export const PRESET_INTRO: Record<"basic" | "full" | "custom", L> = {
  basic: {
    en: "Competitive tuning that leaves the look of Windows untouched. Every item below is backed up first and can be undone with Restore Defaults.",
    ro: "Optimizare competitivă care lasă aspectul Windows neatins. Fiecare element de mai jos este salvat întâi și poate fi anulat cu Restaurează setările inițiale.",
  },
  full: {
    en: "Everything in Basic, plus the Windows visuals and background-service changes, and the Max FPS video preset. Every item is backed up first and can be undone.",
    ro: "Tot ce are Basic, plus modificările de aspect Windows și servicii din fundal, și presetul video Max FPS. Fiecare element este salvat întâi și poate fi anulat.",
  },
  custom: {
    en: "Only the modules you tick are applied. Unticking a module that was applied restores its original state. These are your current selections:",
    ro: "Se aplică doar modulele bifate. Debifarea unui modul aplicat îl readuce la starea inițială. Acestea sunt selecțiile tale curente:",
  },
};

// ------------------------------------------------------------------ backend message translation

const MESSAGE_RULES: [RegExp, string][] = [
  [/^Close CS2 first.*$/, "Închide întâi CS2 (își suprascrie configurația la ieșire)"],
  [/^Exit Steam completely first.*$/, "Închide complet Steam (iconița din tray → Exit); altfel suprascrie opțiunile de lansare la ieșire"],
  [/^CS2 installation not found$/, "Instalarea CS2 nu a fost găsită"],
  [/^cs2_video\.txt not found.*$/, "cs2_video.txt nu a fost găsit – pornește CS2 o dată, apoi încearcă din nou"],
  [/^Steam localconfig\.vdf not found$/, "Fișierul Steam localconfig.vdf nu a fost găsit"],
  [/^no cores selected.*$/, "nu ai selectat niciun nucleu în selectorul de afinitate"],
  [/^([\d.]+) GB RAM detected; needs 16 GB or more$/, "$1 GB RAM detectat; necesită minim 16 GB"],
  [/^no backup – nothing to revert$/, "nu există backup – nimic de anulat"],
  [/^Nothing to restore.*$/, "Nimic de restaurat – nu au fost înregistrate modificări."],
  [/^nothing to change on this system$/, "nimic de modificat pe acest sistem"],
  [/^Not running as Administrator.*$/, "Aplicația nu rulează ca Administrator. Repornește-o și acceptă promptul UAC."],
  [/^System Restore point created\.$/, "Punct de restaurare creat."],
  [/^Restore point not created.*$/, "Punctul de restaurare nu a fost creat (System Protection dezactivat sau există deja unul din ultimele 24 de ore)."],
  [/^backup failed, nothing changed: /, "backup eșuat, nu s-a modificat nimic: "],
  [/^could not save backup, nothing changed: /, "backup-ul nu a putut fi salvat, nu s-a modificat nimic: "],
  [/^could not update backup, nothing changed: /, "backup-ul nu a putut fi actualizat, nu s-a modificat nimic: "],
  [/^revert failed, backup kept: /, "anularea a eșuat, backup-ul este păstrat: "],
  [/ \(rolled back\)$/, " (anulat automat)"],
  [/; rollback also failed: (.*) – backup kept, use Restore Defaults$/, "; și anularea automată a eșuat: $1 – backup păstrat, folosește Restaurează setările inițiale"],
  [/^module no longer exists in this version; backup kept in backup\.json$/, "modulul nu mai există în această versiune; backup păstrat în backup.json"],
  [/^reverted, but backup entry not removed: /, "anulat, dar intrarea din backup nu a fost ștearsă: "],
  [/^CS2 installation not found – CS2 Engine modules will be skipped\.$/, "Instalarea CS2 nu a fost găsită – modulele CS2 vor fi omise."],
];

/** Translate known backend messages to Romanian; unknown text (e.g. Windows errors) is returned unchanged. */
export function translateMessage(msg: string, l: "en" | "ro"): string {
  if (l === "en" || !msg) return msg;
  let out = msg;
  for (const [re, rep] of MESSAGE_RULES) out = out.replace(re, rep);
  return out;
}

/** Map a backend reason/warning to a notice with fix-it steps, if one applies. */
export function noticeForMessage(msg: string): NoticeId | null {
  if (/Close CS2 first/i.test(msg)) return "cs2_running";
  if (/Exit Steam/i.test(msg)) return "steam_running";
  if (/cs2_video\.txt not found/i.test(msg)) return "cs2_cfg_missing";
  if (/CS2 installation not found/i.test(msg)) return "cs2_missing";
  if (/Not running as Administrator/i.test(msg)) return "not_admin";
  if (/Restore point not created/i.test(msg)) return "restore_point";
  if (/WMI/i.test(msg)) return "wmi_failed";
  return null;
}
