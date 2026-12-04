# Kanekt

Send and receive files over local WiFi — no internet, no account, no cloud. One app on your Windows PC, any other device just needs a browser.

## How it works

1. Kanekt runs a small local web server on your PC (port **8080** by default) and shows a **QR code**, a **direct link**, and a **6-digit PIN**.
2. Any phone, tablet or PC on the **same WiFi** scans the QR code or opens the link in its browser. Nothing to install on the other device.
3. The other device downloads the files you shared, or uploads files to your PC.
4. Uploads need your approval first: the PC shows only the file name and size, and the file is sent **only after you accept**. Nothing is downloaded to the PC before approval.
5. Closing the window hides Kanekt to the system tray — the server keeps running. Launching it again brings the same window forward instead of starting a second copy.

## Features

- **Send:** drag & drop or browse files and folders (folders are shared as ZIP). Any device on the same WiFi downloads them from its browser.
- **Receive:** phones and other devices upload files to your PC from their browser. Received files go to your download folder (default `Downloads/Kanekt`); duplicate names are auto-renamed to `file (1).ext`.
- **Approval:** one file shows **Accept / Reject**; multiple files show the list with **Accept all (N) / Reject all**. Each file can also be cancelled individually (×). The sender can cancel a waiting request from its side.
- **Download all:** when more than one file is shared, the phone page offers a **Download all (N)** button that downloads a single ZIP of all files.
- **PIN protection:** every request needs the 6-digit session PIN, shown in the app and embedded in the link. Regenerate it any time.
- **Nearby devices:** other Kanekt PCs on the same WiFi appear in the Send view (UDP broadcast + mDNS discovery). Click **Connect** to open that PC's page.
- **Live progress:** active transfers show a progress bar with percent and speed; downloads support HTTP Range resume.
- **Connected devices:** the panel beside the QR code shows devices connected right now, with name and IP.
- **History:** sent and received files are listed in Settings, with Clear history.
- **In-app updates (installed build):** the app checks GitHub Releases for a newer version shortly after launch, and Settings → Updates has a **Check now** button. When an update is available you can install it from inside the app.
- **Single instance:** launching Kanekt again while it is running only focuses the existing window — there is ever one tray icon.

## Install & first run (Windows)

1. Download the installer (`Kanekt_<version>_x64-setup.exe`) from the [Releases](../../releases) page and install it. A portable `Kanekt.exe` is also built on every push (see Actions).
2. **First run — Windows Firewall:** Windows asks “Allow Kanekt to communicate on networks?” — tick **Private networks** and click **Allow**. Without this, other devices cannot reach the app.
3. On a phone on the same WiFi, scan the QR code or open the link, enter the PIN if asked, then download or upload.

## Settings

- **Port:** Auto is always **8080**; Custom uses exactly the port you enter. If the port is busy, the server stays stopped and the app shows an error with a Retry button.
- **Download folder:** where received files are saved.
- **Require PIN:** turn the session PIN on or off.
- **Approval:** require approval before files from other devices are received.
- **Updates:** check for a newer version now.

## How to build (Windows)

You need Windows 10/11, Rust (stable) and Node.js 20+.

```bash
npm install
npm run tauri build
```

Or double-click `build-windows.bat` — it checks for Rust/Node, builds, and copies `Kanekt.exe` to `dist-windows/`.

GitHub Actions (`.github/workflows/build-windows.yml`) builds the portable exe on every push, and on `v*` tags it builds the signed NSIS installer and publishes a GitHub Release with the updater files (`latest.json`).

## Tech

Tauri v2 + Vite + React + TypeScript frontend; Rust backend (axum + tokio) serving the receiver page and file endpoints on `0.0.0.0:<port>`. Discovery: UDP broadcast (port 47890) + mDNS advertisement of `_kanekt._tcp.local`. The portable build keeps its settings and history next to the exe in a `Kanekt-data` folder — nothing is written to the registry.

## Project layout

- `src/` — React UI (Send / Receive / Settings, QR code)
- `src-tauri/src/main.rs` — Tauri commands, state, settings/history storage
- `src-tauri/src/server.rs` — axum HTTP server, receiver page, Range downloads, multipart uploads
- `src-tauri/src/discovery.rs` — UDP broadcast + mDNS advertisement
- `src-tauri/src/receiver.rs` — receiver HTML served to browsers
- `build-windows.bat` — one-click Windows build
- `.github/workflows/build-windows.yml` — Windows CI build + signed installer release

## Developer

**MD ANIK BISWAS**
Founder & CTO, Codex Solutions
contact@anikbiswas.pro.bd
https://anikbiswas.pro.bd
https://github.com/tonmoylive
