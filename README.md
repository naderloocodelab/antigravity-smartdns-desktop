# Antigravity SmartDNS Desktop — Native Windows UI (فارسی / English)

> **Standalone Native Windows Desktop Control Center (`Win32` GUI — No Web Browser) for SmartDNS Split-Routing, Antigravity Endpoint Patching, TCP Tuning, Auto-Doctor & Safe Rollback. Licensed under MIT.**

🌐 **Languages:** **English** · [فارسی (راهنمای کامل فارسی و توضیح تمام گزینه‌ها)](./README.fa.md)

---

## Key Improvements in v4.0.0

- **100% Native Windows Desktop Window (No Web Browser / No Local HTTP UI):** Double-clicking `antigravity-smartdns-desktop.exe` launches a real Windows desktop window directly inside the `.exe` using native Win32 controls — it never opens a browser tab or localhost web page.
- **Full Explanation for Every Single Option:** Selecting any option in the left panel immediately displays:
  1. **What it is**
  2. **How it relates to Antigravity & your network**
  3. **What exact changes happen on Windows** (files, backups, NRPT rules, SmartDNS relay `127.0.0.1:53`, TCP snapshot)
  4. **When to use it & prerequisites**
- **Bilingual Live Toggle (`فارسی / English`):** Switch the entire native desktop interface and all option guides instantly between Persian and English.
- **Zero-VPN Split SmartDNS Relay + Safe Rollback:** Routes only Google AI & Antigravity endpoints through `127.0.0.1:53` via Windows NRPT while keeping backups for every file and TCP setting.

---

## Option-by-Option Guide

| Option | Command | What It Does | Modifies System? |
| --- | --- | --- | --- |
| **1. System Status** | `status` | Checks local SmartDNS relay, Windows NRPT rules, Antigravity IDE/Language Server/`agy` CLI patch state, and backups. | No (Read-Only) |
| **2. Full Activation** | `unlock` | Patches Antigravity app files (with backup + V8 cache clear), ranks DoH resolvers, starts `127.0.0.1:53` relay, and applies NRPT split-DNS rules. | Yes (Reversible) |
| **3. Patch App Files Only** | `patch-files` | Patches Antigravity IDE, Language Server, and `agy` CLI without modifying Windows DNS/NRPT settings. | Yes (Reversible) |
| **4. SmartDNS Only** | `dns` | Ranks DoH servers, starts the local SmartDNS relay, and applies Windows NRPT rules without touching Antigravity files. | Yes (Reversible) |
| **5. Optimize TCP Stack** | `tune` | Saves a TCP snapshot backup and tunes Windows TCP parameters for stable long-lived AI streams. | Yes (Reversible) |
| **6. Connection Diagnostics** | `diagnostics` | Tests `gemini.google.com`, `aistudio.google.com`, TLS, port 53 conflicts, NRPT, and hosts health. | No (Read-Only) |
| **7. Auto-Doctor Repair** | `doctor --fix` | Audits broken/leftover configurations and applies safe repairs with backups. | Yes (With Backup) |
| **8. Export Report (JSON)** | `report` | Saves a privacy-safe local JSON diagnostic report (no chat contents or tokens). | Writes JSON only |
| **9. Safe Rollback** | `rollback` | Restores original Antigravity files, removes NRPT/hosts entries, stops SmartDNS service, and restores TCP snapshot. | Reverts All Changes |
| **10. Google Account Errors** | `guide` | Explains `#3501`, `Verification Required`, and `Quota exceeded` (account-level restrictions, not network issues). | No (Info Only) |

---

## Easy Windows Installation

### Option 1: Direct `.exe` Download
1. Open [**Releases**](https://github.com/naderloocodelab/antigravity-smartdns-desktop/releases/latest) and download **`antigravity-smartdns-desktop.exe`**.
2. Double-click the `.exe` and approve the Administrator prompt (required for Windows NRPT & SmartDNS service setup).
3. The native Windows desktop window opens directly — read any option's full guide before clicking **Run Selected Action**.

### Option 2: PowerShell Installer (Creates Desktop & Start Menu Shortcuts)

```powershell
irm https://raw.githubusercontent.com/naderloocodelab/antigravity-smartdns-desktop/main/scripts/install.ps1 | iex
```

---

## License (MIT)

- **Copyright (c) 2026 naderloocodelab** — Native Windows Win32 Desktop UI, option-by-option guides, and v4.0.0 packaging.
- **Copyright (c) 2026 bastehcheshm-wq** — Bilingual localization foundation.
- **Copyright (c) 2026 Antigravity Bypass Contributors** — Original upstream core engine ([vezlin1/antigravity-bypass-russia](https://github.com/vezlin1/antigravity-bypass-russia)).
