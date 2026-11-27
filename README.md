# CS2 Optimizer

A **safe, fully reversible** performance optimizer for Counter-Strike 2 and Windows. Every setting is backed up before it changes, and one button puts everything back the way it was.

---

## Description

### What it does

CS2 Optimizer applies performance tweaks for CS2 and Windows, grouped into three modes: **Basic**, **Full** and **Custom**. Each mode explains exactly what it changes.

- **Checks your hardware:** RAM speed (detects whether XMP/EXPO is on), CPU cores (P-cores / E-cores), graphics card and Resizable BAR. When something isn't set up well, it shows you step by step how to fix it safely.
- **Optimizes Windows:** Ultimate Performance power plan, no CPU core parking, Game Mode, HAGS, a 0.5 ms timer while CS2 runs, high priority for `cs2.exe`, network tweaks, and turning off unneeded services (in Full mode).
- **Configures CS2:** generates `autoexec.cfg`, adjusts `cs2_video.txt` (Boost Player Contrast, shadows, anti-aliasing) and sets the Steam launch options.
- **Everything is reversible:** before any change, the original value is saved to `C:\ProgramData\CS2Optimizer\backup.json`. If a change fails, it is rolled back automatically.
- **Explains itself:** every setting, notification and preset has an **ⓘ** button that explains what it does, what it means for you and what the risks are.
- **Bilingual:** the interface is available in **English** and **Romanian**.

### Tech stack

| Component | Technology |
|---|---|
| Desktop app | **Tauri v2** |
| Logic / backend | **Rust**, organized with Clean Architecture (domain → application → infrastructure → presentation) |
| Interface | **TypeScript** + **Vite**, dark theme |
| Windows access | `winreg` (registry), `windows` crate (Win32 API), PowerShell / WMI, `powercfg` |
| Automated builds | **GitHub Actions** (builds the exe and installer on Windows) |

---

## Setup

> Runs on **Windows 10 / 11, 64-bit**.

### Option 1 — Just run the app

1. Download either `CS2-Optimizer-portable.exe` or the installer `CS2 Optimizer_x.x.x_x64-setup.exe` from **Releases**.
2. Start it and click **Yes** on the Administrator (UAC) prompt. The app needs admin rights to change Windows settings.
3. If you see "Windows protected your PC", click **More info → Run anyway**. The message appears because the exe isn't digitally signed.

### Option 2 — Build it yourself

Open **PowerShell** in the project folder:

```powershell
# 1. First time only: install the build tools (Visual Studio Build Tools, Rust, Node.js, WebView2)
Set-ExecutionPolicy -Scope Process Bypass
.\build.ps1 -InstallPrereqs
# close the terminal and open a new one

# 2. Build
.\build.ps1
```

The exe files appear in the **`release\`** folder. The first build takes 5–10 minutes; later builds take under a minute.

| Command | What it does |
|---|---|
| `.\build.ps1` | Builds the portable exe and the installer |
| `.\build.ps1 -Dev` | Starts the app in development mode (run the terminal **as Administrator**) |
| `.\build.ps1 -Test` | Runs the tests |
| `npm run dev` | Opens only the interface in a browser, with sample data (changes nothing) |

### Option 3 — Automated build on GitHub

On every push to `main`, GitHub Actions builds the app. Download the exe files from the **Actions → latest run → Artifacts** tab.

---

## How to use it

**Before applying anything, close CS2 and exit Steam completely** (right-click the tray icon → Exit). Otherwise both overwrite their config files when they close.

### Top bar

| Element | What it does |
|---|---|
| **RAM / CPU / GPU / ReBAR** | Shows the state of your hardware. Red or yellow means something can be improved (for example, XMP is off). The ⓘ button explains the values. |
| **Rescan** | Reads the hardware again, for example after you enable XMP in the BIOS. |
| **🌐 Română / English** | Switches the language of the whole app. |

### The three modes

| Button | What it does |
|---|---|
| **Apply Basic** | Competitive tuning: power, latency, network and CS2 config. **The look of Windows stays unchanged.** |
| **Apply Full** | Everything in Basic, plus Best Performance visual effects (no animations or transparency), SysMain, DiagTrack and Xbox Game Bar turned off, and the "Max FPS" video preset. |
| **Configure** (Custom) | Opens the list of all modules. Tick what you want, choose the CPU cores for CS2, set `fps_max` and the video preset, then click **Apply Custom**. Unticking a module that's already applied restores its original state. |
| **What exactly changes →** | Shows the full list of changes that preset makes. |

### Safety

| Button | What it does |
|---|---|
| **Restore Defaults** | Undoes **every** change the app has made, newest first, using the backup. |
| **Open backup folder** | Opens `C:\ProgramData\CS2Optimizer`, where the backup and logs are stored. |
| **ⓘ** | On any notification, setting or preset: explains what it does and how to fix problems safely. |

After applying, a report lists each module as **Applied**, **Already set**, **Skipped** (with the reason) or **Failed** (rolled back automatically). If the report asks for a restart, restart Windows.

> **Keep the app open (minimized is fine) while you play** if you enabled the 0.5 ms timer or CPU affinity. Both only work while the app is running.

---

## Uninstalling

1. Click **Restore Defaults**.
2. Restart Windows.
3. Uninstall the app (or delete the portable exe). Optionally, delete the `C:\ProgramData\CS2Optimizer` folder too.

---

*This project is not affiliated with Valve, Microsoft, NVIDIA or AMD. The app never reads or modifies the game's memory. It only changes CS2's config files, its launch options and standard Windows settings.*
