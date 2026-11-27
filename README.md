# CS2 Optimizer

Optimizator **sigur și reversibil** pentru Counter-Strike 2 și Windows. Fiecare setare modificată este salvată înainte, iar un singur buton readuce totul la starea inițială.

---

## Descriere

### Ce face

CS2 Optimizer aplică optimizări de performanță pentru CS2 și Windows, grupate în trei moduri: **Basic**, **Full** și **Personalizat**. Fiecare are o explicație clară a ce schimbă exact.

- **Verifică hardware-ul:** viteza RAM (detectează dacă XMP/EXPO e activ), nucleele CPU (P-core / E-core), placa video și Resizable BAR. Când ceva nu e configurat bine, îți arată pas cu pas cum rezolvi în siguranță.
- **Optimizează Windows:** plan de alimentare Ultimate Performance, dezactivarea parcării nucleelor, Game Mode, HAGS, timer de 0,5 ms cât rulează CS2, prioritate ridicată pentru `cs2.exe`, setări de rețea, dezactivarea serviciilor inutile (în modul Full).
- **Configurează CS2:** generează `autoexec.cfg`, ajustează `cs2_video.txt` (Boost Player Contrast, umbre, anti-aliasing) și setează opțiunile de lansare din Steam.
- **Totul e reversibil:** înainte de orice modificare, valoarea originală este salvată în `C:\ProgramData\CS2Optimizer\backup.json`. Dacă o modificare eșuează, este anulată automat.
- **Se explică singur:** fiecare setare, notificare și preset are un buton **ⓘ** care explică ce face, ce înseamnă pentru tine și ce riscuri are.
- **Bilingv:** interfața este disponibilă în **română** și **engleză**.

### Tehnologii

| Componentă | Tehnologie |
|---|---|
| Aplicație desktop | **Tauri v2** |
| Logică / backend | **Rust**, organizat pe Clean Architecture (domain → application → infrastructure → presentation) |
| Interfață | **TypeScript** + **Vite**, temă dark |
| Acces Windows | `winreg` (registru), `windows` crate (Win32 API), PowerShell / WMI, `powercfg` |
| Build automat | **GitHub Actions** (compilează exe-ul și installerul pe Windows) |

---

## Setup

> Funcționează pe **Windows 10 / 11, 64-bit**.

### Varianta 1 — Doar rulezi aplicația

1. Descarcă de la **Releases** fie `CS2-Optimizer-portable.exe`, fie installerul `CS2 Optimizer_x.x.x_x64-setup.exe`.
2. Pornește-l și apasă **Da** la fereastra de Administrator (UAC). Aplicația are nevoie de drepturi de admin ca să modifice setările Windows.
3. Dacă apare „Windows protected your PC”, apasă **More info → Run anyway**. Mesajul apare pentru că exe-ul nu este semnat digital.

### Varianta 2 — Compilezi singur din cod

Deschide **PowerShell** în folderul proiectului:

```powershell
# 1. Prima dată: instalează uneltele necesare (Visual Studio Build Tools, Rust, Node.js, WebView2)
Set-ExecutionPolicy -Scope Process Bypass
.\build.ps1 -InstallPrereqs
# închide terminalul și deschide unul nou

# 2. Compilează
.\build.ps1
```

Exe-urile apar în folderul **`release\`**. Primul build durează 5–10 minute, iar următoarele sub un minut.

| Comandă | Ce face |
|---|---|
| `.\build.ps1` | Compilează exe-ul portable și installerul |
| `.\build.ps1 -Dev` | Pornește aplicația în mod dezvoltare (rulează din terminal **ca Administrator**) |
| `.\build.ps1 -Test` | Rulează testele |
| `npm run dev` | Deschide doar interfața în browser, cu date de test (nu modifică nimic) |

### Varianta 3 — Build automat pe GitHub

La fiecare push pe `main`, GitHub Actions compilează aplicația. Exe-urile se descarcă din tab-ul **Actions → ultimul build → Artifacts**.

---

## Cum se folosește

**Înainte să aplici ceva, închide CS2 și ieși complet din Steam** (click dreapta pe iconița din tray → Exit). Altfel cele două își suprascriu fișierele de configurare la închidere.

### Bara de sus

| Element | Ce face |
|---|---|
| **RAM / CPU / GPU / ReBAR** | Arată starea hardware-ului. Roșu sau galben înseamnă că ceva poate fi îmbunătățit (de exemplu XMP inactiv). Butonul ⓘ explică valorile. |
| **Rescanează** | Citește din nou hardware-ul, de exemplu după ce ai activat XMP în BIOS. |
| **🌐 Română / English** | Schimbă limba întregii aplicații. |

### Cele trei moduri

| Buton | Ce face |
|---|---|
| **Aplică Basic** | Optimizare competitivă: alimentare, latență, rețea, configurare CS2. **Aspectul Windows rămâne neschimbat.** |
| **Aplică Full** | Tot ce face Basic, plus efecte vizuale pe Performanță maximă (fără animații și transparență), oprirea SysMain, DiagTrack și Xbox Game Bar și presetul video „Max FPS”. |
| **Configurează** (Personalizat) | Deschide lista tuturor modulelor. Bifezi ce vrei, alegi nucleele CPU pentru CS2, setezi `fps_max` și presetul video, apoi apeși **Aplică Personalizat**. Debifarea unui modul deja aplicat îl readuce la starea inițială. |
| **Ce se schimbă exact →** | Arată lista completă a modificărilor pe care le face presetul respectiv. |

### Siguranță

| Buton | Ce face |
|---|---|
| **Restaurează setările inițiale** | Anulează **toate** modificările făcute de aplicație, de la cea mai nouă la cea mai veche, folosind backup-ul. |
| **Deschide folderul de backup** | Deschide `C:\ProgramData\CS2Optimizer`, unde sunt backup-ul și log-urile. |
| **ⓘ** | Pe orice notificare, setare sau preset: explică ce face și cum rezolvi problemele în siguranță. |

După aplicare apare un raport cu fiecare modul: **Aplicat**, **Deja setat**, **Omis** (cu motivul) sau **Eșuat** (anulat automat). Dacă raportul cere restart, repornește Windows.

> **Lasă aplicația deschisă (minimizată e ok) cât joci** dacă ai activat timer-ul de 0,5 ms sau afinitatea CPU. Acestea funcționează doar cât aplicația rulează.

---

## Dezinstalare

1. Apasă **Restaurează setările inițiale**.
2. Repornește Windows.
3. Dezinstalează aplicația (sau șterge exe-ul portable). Opțional, șterge și folderul `C:\ProgramData\CS2Optimizer`.

---

*Proiectul nu este afiliat cu Valve, Microsoft, NVIDIA sau AMD. Aplicația nu citește și nu modifică memoria jocului. Schimbă doar fișierele de configurare ale CS2, opțiunile de lansare și setări standard din Windows.*
