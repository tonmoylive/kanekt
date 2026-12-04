# Kanekt 1.0.13 — Portable WiFi Local File Transfer

## What's new in v1.0.13

In-app auto-update (installer distribution) + publisher fix.
Everything else from v1.0.12 is unchanged.

- **Publisher is now "codex@mdanikbiswas":** the Windows Firewall
  prompt used to read "Publisher: anik" (Tauri falls back to the
  middle part of the app identifier when no publisher is set). The
  bundle publisher is now set explicitly, so the firewall prompt
  and the exe's version info show "codex@mdanikbiswas".
- **In-app auto-update:** the installed (NSIS) build now checks
  GitHub Releases for a newer version — silently a few seconds
  after launch, plus a "Check now" button in Settings → Updates.
  When an update is available the app shows its version and
  release notes with [Update now] / [Later]; Update now downloads,
  verifies (signed), installs and relaunches the app. Updates are
  published automatically by GitHub Actions when a `v*` tag is
  pushed. Note: auto-update works for the installed build only —
  the portable exe still shows the update dialog, which installs
  the setup version.

## What's new in v1.0.12

Four fixes from Anik's v1.0.11 test on his real Windows PC.
Everything else from v1.0.11 is unchanged.

- **Port: Auto is always 8080:** the old Auto mode scanned for the
  next free port and silently served on 8081/8082 while Settings
  still said 8080. Now Auto is strictly 8080 and Custom is exactly
  the user's port — no fallback anywhere. If the chosen port is
  busy, the server stays stopped and the app shows a red error
  banner instead of the QR/link, with a Retry button. (The usual
  cause of a busy 8080 was a second Kanekt running in the tray —
  see single instance below.)
- **Text selection off:** the desktop app no longer lets text be
  selected (it felt like a browser). Editable fields — the custom
  port input — still work normally. The phone page is untouched.
- **Know about Developer:** a card at the bottom of the Settings
  page — MD ANIK BISWAS, Founder & CTO, Codex Solutions,
  contact@anikbiswas.pro.bd (tap the email to open the mail app).
- **Single instance:** launching Kanekt.exe again while it is
  already running (e.g. hidden in the tray) no longer starts a
  second process with a second tray icon. The second launch exits
  at once and the running app's window is shown and focused.
  Closing the window still hides to the tray; Quit from the tray
  still quits for real.

## What's new in v1.0.11

Two grouped-approval fixes from Anik's v1.0.10 test on his real phone,
plus a privacy fix: files no longer reach the PC before approval.
Everything else from v1.0.10 is unchanged.

- **Metadata-first approval (no preload):** the phone now sends ONLY
  file names + sizes first. The popup on the PC shows just the name
  and size; file bytes are only uploaded after the user approves, and
  go straight to the download folder. Nothing is stored on the PC
  before approval — no temp files, no preload. Uploads without an
  approved request are refused with a 403. The phone can cancel a
  waiting request from its side.
- **Single file shows Accept / Reject:** a one-file approval batch no
  longer says "Accept all / Reject all" — the buttons read just
  "Accept" and "Reject". Multi-file batches still show
  "Accept all (N)" / "Reject all".
- **One tap covers the whole batch:** one approval gates the whole
  send request, so the phone never asks per file. Per-file cancel (×)
  is unchanged — a cancelled file is simply not uploaded.

## What's new in v1.0.10

Six changes from Anik's v1.0.9 test on his real PC + phone. Everything
else from v1.0.9 is unchanged (portrait 440x780 window, light only,
hidden scrollbar, sticky desktop footer, Connected devices, QR first,
approval for incoming uploads, live progress bars, new black WiFi+folder
logo, Inter font on the phone page).

- **Receive view matches the Send view:** the Receive view's top
  section is now the same interface as Send — QR box on the left,
  Connected devices panel on the right, same height, then link + Copy
  and PIN + Regenerate. One shared helper renders the top row for
  both views so they cannot drift apart again.
- **Download folder section removed from Receive:** the Receive view
  no longer shows the Download folder card (the same setting already
  lives in Settings). Instead there is a single folder icon button at
  the right end of the Active transfers card header — clicking it
  opens the download folder (same open-folder command as before).
- **Settings page restyled:** the plain Settings page now uses the
  same card language as the rest of the app — Connection, Files,
  Security and History cards with icon chips and section titles.
  Every control and its behaviour is unchanged (port mode, custom
  port, download folder chooser, PIN toggle, approval toggle,
  history list with Clear history).
- **Home icon only:** the Settings page back button is now just the
  home icon (the "Send" text is gone), matching the gear-only
  Settings button. Both header nav buttons are icon-only.
- **Download all on mobile:** when more than one file is shared, the
  phone page shows a "Download all (N)" button in the Files to
  download card. It downloads one server-built ZIP
  ("Kanekt-files.zip") of all shared files via the new
  GET /api/download-all endpoint (missing files are skipped, the ZIP
  is streamed from a temp file, never held in memory). Single-file
  Download buttons are unchanged.
- **Grouped approval — one batch, one tap:** files sent in one Upload
  action from a phone now form ONE approval batch (one
  X-Kanekt-Batch-Id per Upload click). The app shows one approval
  card per batch with the file list, a × on each row to cancel that
  file only, and a single Accept all / Reject all. A popup modal also
  opens when a new batch first arrives, with the same file list and
  buttons; closing it (× or backdrop) only dismisses it — the files
  stay pending in the inline card, and a dismissed batch never pops
  up again in the same session. Files sent without a batch id (old
  clients, curl) each form their own single-file batch. Approval OFF
  behaviour is unchanged (direct save, no pending, no popup).

## What's new in v1.0.9

Three changes, everything else from v1.0.8 is unchanged.
- **Header icons:** the Settings button in the main views is now
  just a gear icon (inline SVG, no "Settings" text), and the back
  button on the Settings page now shows a home icon next to "Send"
  (inline SVG house, replacing the ← arrow).
- **QR beside Connected devices (mockup approved 2026-12-03):**
  the Connected devices section moved up beside the QR code in the
  Send view — QR on the left, Connected devices panel on the right,
  same height. The lower cards are now only Shared files, Active
  transfers and Nearby devices. The panel scrolls internally if
  more than 2 devices are connected, and shows a designed empty
  state when none are. The Receive view is unchanged.

## What's new in v1.0.8

Card UI redesign (both mockups approved by Anik on 2026-12-03) plus a
fixed font on the phone page. Everything else from v1.0.7 is unchanged
(portrait 440×780 window, light only, hidden scrollbar, sticky desktop
footer, Connected devices, QR first, approval for incoming uploads,
live progress bars, new black WiFi+folder logo).

- **Desktop — lower sections redesigned:** Shared files, Active
  transfers, Connected devices and Nearby devices are now soft cards
  (#f8fafc, 1px border, 12px radius) with a tinted icon chip, title
  and count/status pill in the header. Shared files have file-type
  chips (blue PDF, green JPG, purple MP4, amber ZIP), name, size and
  a remove button; the sub-line under a file reads just "Shared"
  (the mockup's "Tap to open" was a mistake — the app has no such
  action). Active transfers show a status pill (Downloading /
  Uploading / Done / Waiting approval / …) and a green bar when done.
  Connected devices show an avatar, name, "IP · type" and a green
  Connected pill; Nearby devices show an avatar, name, "IP:port ·
  seen …" and a Connect button (same behaviour as the old Open
  button). Empty states are designed dashed areas inside the card,
  not bare "No … yet." lines. The approval section is a card in the
  same language (amber accent) and still sits above Active transfers.
- **Phone receiver page — card UI:** the same card language —
  "Connected to" device card (PC avatar, device name, "IP · Windows
  PC", green Connected pill), Files to download card (type chips,
  "size · TYPE" sub-line, blue Download button per file), Send a file
  card (dashed Choose files zone, selected files with progress bar
  and meta line, full-width Upload button). The header "● Connected"
  indicator is removed — the pill in the device card is the only
  connected indicator, and the card only appears after a successful
  /api/files load (wrong PIN shows nothing). PIN row, one-file-per-
  request uploads with X-Kanekt-File-Size, waiting-for-approval
  polling, 2s toast and the footer pinned at the viewport bottom are
  all unchanged.
- **Fixed font on mobile:** the receiver page now uses bundled Inter
  (OFL, `src-tauri/assets/fonts/`, served as `/fonts/*.woff2` with
  @font-face weights 400/500/600/700) instead of the phone's system
  font, so the page looks the same on every phone. The stack keeps
  `system-ui` as a fallback, so Bengali characters in file names
  (Inter has no Bengali glyphs) still render via the phone's system
  font instead of tofu. Desktop font is unchanged (system-ui).

## What's new in v1.0.7

Two changes Anik asked for on 2026-12-03. Everything else from v1.0.6
is unchanged (portrait 440×780 window, light only, hidden scrollbar,
sticky desktop footer, Connected devices, QR first, approval for
incoming uploads, live progress bars).

- **New logo:** the old blue-circle monitor+WiFi icon is replaced
  everywhere (app header, phone receiver page, exe/tray icon) with
  Anik's new black line-art logo — three WiFi arcs over a folder
  outline inside a thin rounded square. The logo is square, so the
  old circular `border-radius: 50%` on the header icons is now
  `border-radius: 8px` (a 50% radius would have cropped the WiFi
  arcs at the corners).
- **Phone receiver page — footer at the bottom:** on a short page
  (no files shared yet) the footer used to sit right after the
  Upload button with a big empty area below it. The page is now a
  full-viewport flex column (`body` `min-height: 100dvh`, `.page`
  `flex: 1`, footer `margin-top: auto`), so the footer sits at the
  very bottom of the phone display when content is short, and flows
  naturally after long content when the page scrolls. The desktop
  app footer is unchanged (already sticky/visible).

## What's new in v1.0.6

Three fixes Anik reported on 2026-12-02 (screenshot, v1.0.5). Everything
else from v1.0.5 is unchanged (portrait 440×780 window, light only, hidden
scrollbar, sticky footer, Connected devices, QR first).

- **Bug 1 — download stuck at "downloading" after 100%:** hyper/axum
  stops polling a body stream once Content-Length bytes are sent, so the
  old `ProgressStream` never saw the stream end and the transfer stayed
  "downloading" at 44.0 KB / 44.0 KB · 100%. The stream now knows its
  expected end offset and marks the transfer "done" (with `finished_at`)
  the moment that many bytes are sent; `list_transfers()` also
  auto-corrects any entry with size>0 && transferred>=size that still
  says "downloading", and drops entries finished more than 120s ago so
  done transfers do not pile up. The download test now asserts the
  status itself is "done", not just the byte count.
- **Bug 2 — upload showed no progress bar:** the bar only rendered when
  `size > 0`, but the server always created upload transfers with
  `size: 0`. The receiver page now sends files one per request, each
  with header `X-Kanekt-File-Size`, and the server uses it as the
  transfer size (fallback: request Content-Length minus multipart
  overhead, flagged `size_estimate` so the UI clamps the shown percent
  to 99% until the field ends). When the size is still unknown, the UI
  renders an indeterminate animated bar, so an upload never shows
  without a bar again.
- **Bug 3 — NEW: approval for incoming uploads:** a phone/browser upload
  no longer lands straight in the download folder. By default
  (`Settings.approval_required`, default true, toggle in Settings)
  uploads stream to a temp file in `Kanekt-data/cache/pending/` and
  appear in the app as "Incoming files — approval needed" (Send view
  and Receive view) with the file name, size, sender name/IP and
  Accept / Reject buttons. Accept moves the file into the download
  folder (dedup name) and records history; Reject deletes the temp
  file. The phone polls new endpoint `/api/upload-status?id=...` every
  2s until "approved" or "rejected". With approval off, the exact
  v1.0.5 direct-save behaviour is kept. Orphaned pending temp files
  from a previous run are deleted on launch.

## What's new in v1.0.5

Four UI/behaviour changes Anik asked for on 2026-12-02. Everything else
from v1.0.4 is unchanged (portrait 440×780 window, light only, QR first,
History in Settings, native drag & drop, PIN, server, discovery).

- **Scroll without a visible scrollbar:** the middle content area still
  scrolls (wheel, touchpad, touch, keyboard) but no scrollbar track or
  thumb is shown (`.scroll` in `src/App.css`: `scrollbar-width: none`,
  `-ms-overflow-style: none`, `::-webkit-scrollbar { width: 0; ... }`).
  Scrolling is NOT disabled — `overflow:hidden` was not used.
- **Connected device name:** the Send view has a new "Connected devices"
  section (above "Nearby devices") listing devices actually connected
  right now — green dot, name, IP. The server records every
  authenticated request (`/api/files`, `/download/:id`, `/upload`) with
  the peer IP (axum `ConnectInfo`) and User-Agent; the name comes from a
  discovered Kanekt peer with the same IP, else from the User-Agent
  (Android device / iPhone / Windows PC / Mac / Linux PC / Browser).
  Entries older than 5 minutes are pruned; new Tauri command
  `get_connected_devices`, polled every 1s. The receiver page also shows
  the PC's name as "Connected to \<name\>" (from new `device_name` in
  `/api/health`: COMPUTERNAME, else HOSTNAME, else "This PC").
- **Live progress bar with % and speed:** downloads now stream through a
  `ProgressStream` wrapper in `server.rs` that updates each transfer's
  `transferred` and new `speed_bps` per chunk and marks it done when the
  stream ends; uploads already updated `transferred` and now also set
  `speed_bps`. The Active transfers list (now in both the Send view and
  the Receive view) renders a progress bar plus e.g. "45% · 12.4 MB/s"
  (percent + B/s, KB/s or MB/s; "—" when no speed is known yet).
  Transfers + connected devices poll every 1s so the bar visibly moves.
- **Footer always visible:** the desktop layout is now `.app` (flex
  column, `height:100vh`) > `.scroll` (flex:1, scrollable, scrollbar
  hidden) + footer outside the scroll container, so the footer
  `Kanekt 1.0.5 - © MD ANIK BISWAS` stays pinned at the bottom while
  scrolling. The receiver page footer is `position:sticky; bottom:0`
  for the same effect on phones.

## What's new in v1.0.4

Fixes for 3 issues Anik reported on v1.0.3 (with a phone screenshot of
the mobile receiver page). No other behaviour changes.

- **Issue 1 — Window height:** the window is now 440×780 (`tauri.conf.json`,
  `resizable: true`, `minHeight: 620`, `maximizable: false` unchanged) and
  the app clamps its height at startup to the primary monitor
  (`main.rs` setup: `primary_monitor()`, height = min(780, monitor − 80),
  floor 620). The app content is scrollable (`.app` is now
  `height:100vh; overflow-y:auto` instead of `min-height:100vh` with no
  scroll), so the footer and Settings stay reachable on short laptop
  screens. The QR is also a little smaller (168px → 150px).
- **Issue 2 — Mobile receiver page:** (a) the header no longer shows a
  "K" letter — the v1.0.3 header-icon fix had only reached the desktop
  app. The receiver page now shows the real icon as
  `<img src="/icon.png">`, served by a new `GET /icon.png` route in
  `server.rs` (`include_bytes!("../icons/icon.png")`, `image/png`).
  (b) The upload box is fixed: `.drop` is now a flex column
  (`display:flex;flex-direction:column;align-items:center;justify-content:center;width:100%;min-height:92px`)
  with a real SVG upload icon (the ⇪ character rendered inconsistently
  on mobile Chrome), so it renders as a full-width box with "Choose
  files" inside it instead of a collapsed strip. (c) The PIN box is
  hidden once the PIN from the URL works and the file list loads
  (the PIN is already shown in the pinrow and the page is Connected);
  it comes back only if loading fails with a wrong PIN.
- **Issue 3 — Footer everywhere:** now exactly
  `Kanekt 1.0.4 - © MD ANIK BISWAS` (desktop app, receiver page, README).

## What's new in v1.0.3

New UI, approved by Anik from mockups (see `ui-mockup/`). No feature
changes — every v1.0.2 feature still works (native drag & drop, local
server, PIN, QR/link, discovery, folder auto-ZIP, Range resume).

- **Portrait window:** 440×860, not resizable, no maximize button
  (`maximizable: false`, minimize + close only).
- **Light mode only:** the dark theme is gone entirely — no theme setting,
  no theme toggle. The light mockup palette is the only UI.
- **Main page order:** QR code first (centred), then the link row
  (link + Copy), then the PIN row (PIN + Regenerate), then the
  Send/Receive segmented tabs with up/down-arrow icons, then the
  dropzone (Browse Files / Browse Folder), then Shared files, then
  Nearby devices. The "Download QR (PNG)" button is removed.
- **No taglines:** every hint/comment paragraph under the options is
  removed — only labels, values and controls remain.
- **Navigation:** Send, Receive, Settings only. The History tab is gone;
  History now lives inside Settings (below Download folder / Port /
  Require PIN), with Clear history.
- **Footer (every view):** `Kanekt 1.0.3 - Develop by MD ANIK BISWAS`.
- **Toast:** the old persistent toast with a × dismiss button is replaced
  by a floating dark pill bottom-right that auto-hides after 2 seconds
  (`showToast` in `src/App.tsx`, `setTimeout(..., 2000)`).
- **Mobile receiver page** (`src-tauri/src/receiver.rs`) restyled to the
  approved mobile mockup: light, Kanekt header + green "Connected" +
  PIN, "Files to download" rows with blue Download buttons, "Send a file
  to this PC" with Choose files + Upload and a live progress bar (XHR
  upload progress events), same footer. Same endpoints and PIN auth.
- **New app icon:** the blue-circle monitor + WiFi + folder icon Anik
  supplied. It now appears in the app header (bundled `src/assets/icon.png`,
  `<img>` — the v1.0.1 mistake was leaving a plain "K" letter in the
  header while only the exe icon changed), the window/tray icon, and the
  Windows exe icon (`src-tauri/icons/` regenerated RGBA from the new
  source). Header verified by screenshot under Xvfb.

## What's new in v1.0.2

Fixes the v1.0.1 bug where dragging files onto the Send dropzone added
nothing. Root cause: the only drop handler was HTML5
`e.dataTransfer.files[].path`, but in Tauri's WebView2/Chromium a dropped
`File` object has no `.path` property (that is Electron-only), so the path
list was always empty. The app now uses Tauri v2's native drag-drop event
(`getCurrentWebview().onDragDropEvent` from `@tauri-apps/api/webview`) as
the primary path — it fires window-wide and delivers real filesystem paths
for files and folders (folders still go through the auto-ZIP path). The
HTML5 drop handler is kept only as a visual fallback and no longer shows
the misleading "works on Windows" toast. Dropping a file anywhere on the
window can no longer navigate the WebView away (window-wide dragover/drop
preventDefault). Browse Files / Browse Folder are unchanged.

## What's new in v1.0.1

Fixes the v1.0 bug where scanning the QR code opened the receiver page in a
phone browser as raw HTML source instead of a rendered page. Root cause: the
axum `/` handler returned the HTML as a plain string, which axum serves as
`text/plain`. It now returns `Html(...)`, so the page is served as
`text/html; charset=utf-8` and renders normally. Also ships the new app icon (monitor + WiFi) Anik supplied. No other behaviour changed.

Kanekt is a portable Windows app for sending and receiving files over your
local WiFi. No internet, no install, no account, no admin rights.

- **Portable:** one `Kanekt.exe`. Double-click and it runs. Settings and
  history live next to the exe in a `Kanekt-data` folder — nothing is written
  to the registry.
- **Send:** drag & drop or Browse files / folders (folders are auto-ZIPped).
  Any device on the same WiFi can download them from a browser.
- **Receive:** another device uploads files to your PC from its browser.
  Files land in your download folder (default `Downloads/Kanekt`).
- **Connect:** scan the QR code or open the direct link
  `http://<your-PC-IP>:<port>/?pin=<6-digit-PIN>`. A session PIN protects
  every request; regenerate it any time from the app.
- **Nearby devices:** Kanekt PCs on the same WiFi appear in Send view
  (UDP broadcast on port 47890 + mDNS `_kanekt._tcp.local` advertisement).
  Click Open to load that PC's receiver page.
- **Resume:** browser downloads support HTTP Range requests, so a paused
  or interrupted download can resume. Browser uploads can be cancelled
  from the Receive view. In-app transfers are served over the same HTTP
  server, so the same resume rules apply to downloads.

## How to use (Windows)

1. Copy `Kanekt.exe` anywhere (Desktop, USB stick) and double-click it.
2. **First run — Windows Firewall:** Windows will ask
   “Allow Kanekt to communicate on networks?” — tick **Private networks**
   and click **Allow**. Without this, other devices cannot reach the app.
   (If you missed it: Settings → Windows Security → Firewall → Allow an
   app → Kanekt.)
3. The app shows your LAN IP, port, link, QR code and 6-digit PIN.
4. On a phone / other PC on the **same WiFi**, scan the QR code or open
   the link in a browser, enter the PIN if asked, then download the shared
   files or upload files to this PC.
5. To share a file: Send view → drag & drop, or Browse Files / Browse Folder.
6. Received files go to the folder shown in Receive view (Change to pick
   another). Duplicate names are auto-renamed to `file (1).ext`.

## How to build on Windows (3 steps)

You need Windows 10/11, Rust (stable) and Node.js 20+.

Option A — double-click: run `build-windows.bat` in this folder. It checks
for Rust/Node, installs the Tauri CLI if needed, builds, and copies
`Kanekt.exe` to `dist-windows/`.

Option B — manual:
```
npm install
npm run tauri build
```
The exe is at `src-tauri/target/release/Kanekt.exe` (portable — copy it
alone; no installer is produced in this configuration).

Option C — GitHub Actions: push this repo to GitHub; the workflow in
`.github/workflows/build-windows.yml` builds on `windows-latest` and
uploads `Kanekt.exe` as an artifact. Download it from the Actions run.

## Tech

Tauri v2 + Vite + React + TypeScript frontend; Rust backend (axum + tokio)
serving the receiver page and file endpoints on `0.0.0.0:<port>`
(default 8080, auto-increments if busy). Discovery: UDP broadcast
(47890) + mdns-sd advertisement of `_kanekt._tcp.local`.

## Known limits (v1.0)

- Windows exe is built on Windows / GitHub Actions. Cross-compiling
  Tauri/WebView2 from Linux was attempted and is not supported by this
  repo's build (see build notes below).
- Upload progress from a browser is shown as a transfer entry; live
  byte-level progress for browser downloads is tracked by the browser.
  Download entries are marked when the transfer starts.
- In-app (Tauri) transfers between two Kanekt PCs use the receiver web
  page: click a nearby device → Open → upload/download in the browser.
  A native app-to-app protocol is a v1.1 candidate.
- Port changes in Settings need an app restart to take effect.
- Only devices on the same local network can connect. This is by design —
  files never go through the internet.

## Build notes (Linux VM, 2026-11-30)

- Rust 1.100.1 installed via rustup; Node v24.22.1.
- `npm install` + `cargo check` + `cargo test` + `cargo tauri build`
  (Linux) all pass. Frontend (`tsc + vite build`) passes.
- **Windows exe: BUILT on this Linux VM** by cross-compile
  (`x86_64-pc-windows-gnu` + mingw-w64 gcc 13.2):
  `src-tauri/target/x86_64-pc-windows-gnu/release/kanekt.exe` (6.3 MB,
  PE32+ GUI x86-64, imports WebView2Loader.dll). Only the NSIS installer
  bundling fails on Linux (`makensis.exe: No such file or directory`) —
  the portable exe itself links fine. The exe was NOT executed on
  Windows here (no Wine/Windows in this VM), so first launch on a real
  Windows PC is still the final check; GitHub Actions (below) is the
  fallback if it fails to start.
- System tray is implemented (tray icon + Show/Quit menu, double-click
  to restore; closing the window hides Kanekt to the tray). On Linux
  under Xvfb it logs a harmless `libayatana-appindicator` warning
  (no D-Bus session in the VM); on a real Windows desktop the tray
  uses the native Windows tray.
- Portable delivery = `Kanekt.exe` + `WebView2Loader.dll` side by side
  (the loader DLL is required at runtime; it ships in `dist-windows/`).
- **Build pitfall found:** a plain `cargo build --release` binary loads
  the Vite dev URL (`http://localhost:1420`) and shows a blank
  “Could not connect to localhost” page. Always build with the Tauri
  CLI (`npm run tauri build` / `build-windows.bat`), which embeds the
  frontend correctly — verified by screenshot under Xvfb.
- `KANEKT_FIXED_PIN` env var: test/dev override for the session PIN so
  automated tests can exercise the PIN-protected endpoints. Never set
  it in normal use.
- `cargo test` (1 test) passes: full download 200 + exact bytes, Range
  resume 206 with correct `Content-Range`, wrong PIN 401, unknown id 404.
- Live server test (Linux binary under Xvfb): `/api/health` → 200
  `{"status":"ok","version":"1.0.0"}`; receiver page served; `/api/files`
  401 without/wrong PIN, 200 `[]` with PIN; multipart upload with PIN
  saved the file, duplicate name auto-renamed to `up1 (1).txt`;
  `/api/transfers` showed both uploads as done; history persisted to
  `Kanekt-data/history.json`. UI screenshot verified: dark UI, QR code,
  link, LAN IP, port, PIN, drag & drop zone all render.
- mDNS registration fails inside this sandbox (`Operation not permitted`
  on the multicast socket) — environment restriction, not an app bug;
  UDP broadcast discovery is untested in this VM for the same reason.
  Both need a real Windows + home WiFi check.

## Build notes (v1.0.1, Linux VM, 2026-12-01)

- Bug fixed: `/` served the receiver page as `text/plain` (axum default for
  a plain-string handler), so phone browsers showed raw HTML source. Now
  returns `Html(...)` -> `text/html; charset=utf-8`. Regression test
  `root_serves_html_content_type` asserts 200 + `text/html` + doctype.
- `cargo test --release`: 2 passed (new test + download/Range test).
  `npm run build` (tsc + vite) passes. Linux `npm run tauri build`: exit 0
  (deb/rpm/AppImage 1.0.1 bundles).
- Live Linux binary under Xvfb: `GET /` -> 200 `content-type:
  text/html; charset=utf-8`, body starts `<!doctype html>`;
  `/api/health` -> `{"name":"Kanekt","status":"ok","version":"1.0.1"}`;
  `/api/files` 401 without PIN, 200 `[]` with PIN.
- New app icon from Anik's image (monitor + WiFi, 1080x1080 JPG):
  regenerated `src-tauri/icons/` as RGBA PNGs (512/256/128/32) + multi-size
  ICO (16/32/48/256). Note: Tauri requires RGBA PNGs — RGB PNGs fail the
  build (`icon ... is not RGBA`). Verified the Windows exe embeds the new
  icon: `wrestool` extracted the group_icon from the exe and its 256x256
  image is pixel-identical to the new 256x256 icon.
- Windows exe cross-built on this Linux VM (`x86_64-pc-windows-gnu` +
  mingw-w64): `kanekt.exe` 6.4 MB, PE32+ GUI x86-64. Only the NSIS installer
  step fails on Linux (`makensis.exe: No such file or directory`) — the
  portable exe itself is unaffected. Exe NOT executed on Windows here;
  first launch on a real Windows PC is still the final check.
- Environment fixes needed again this run: `libzstd1` had reverted to the
  `+hatch2` build, blocking `-dev` installs — downgraded to stock
  `1.5.5+dfsg2-2build1.1`, then installed `libgtk-3-dev`,
  `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev` (link step needed
  them; runtime-only libs were present but `-dev` symlinks were missing).

## Project layout

- `src/` — React UI (Send / Receive / History / Settings, QR code)
- `src-tauri/src/main.rs` — Tauri commands, state, settings/history storage
- `src-tauri/src/server.rs` — axum HTTP server, receiver page, Range downloads, multipart uploads
- `src-tauri/src/discovery.rs` — UDP broadcast + mDNS advertisement
- `src-tauri/src/receiver.rs` — receiver HTML served to browsers
- `build-windows.bat` — one-click Windows build
- `.github/workflows/build-windows.yml` — Windows CI build
