import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import QRCode from "qrcode";
import iconUrl from "./assets/icon.png";

type ServerInfo = { lan_ip: string; port: number; link: string; pin: string; pin_enabled: boolean; download_dir: string; server_error: string | null };
type SharedFile = { id: string; name: string; path: string; size: number; is_dir: boolean; zip_path?: string | null };
type HistoryEntry = { id: string; name: string; size: number; direction: string; peer: string; time: string; status: string };
type Peer = { name: string; ip: string; port: number; last_seen: string };
type Settings = { port_mode: string; custom_port: number; download_dir: string; pin_enabled: boolean; approval_required: boolean };
type Transfer = { id: string; name: string; size: number; transferred: number; status: string; direction: string; speed_bps: number; size_estimate?: boolean };
type PendingFile = { id: string; name: string; size: number; status: string };
type PendingBatch = { batch_id: string; sender_name: string; sender_ip: string; time: string; files: PendingFile[] };
type ConnectedDevice = { ip: string; name: string; last_seen: number };

function fmt(n: number): string {
  if (n > 1073741824) return (n / 1073741824).toFixed(2) + " GB";
  if (n > 1048576) return (n / 1048576).toFixed(1) + " MB";
  if (n > 1024) return (n / 1024).toFixed(1) + " KB";
  return n + " B";
}

function fmtSpeed(bps: number): string {
  if (bps > 1048576) return (bps / 1048576).toFixed(1) + " MB/s";
  if (bps > 1024) return (bps / 1024).toFixed(1) + " KB/s";
  return bps + " B/s";
}

// --- Card UI (v1.0.8, approved mockup) ---
// Small inline SVG icons used in card headers / empty states.
const IcoFolder = () => (<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7z" /></svg>);
const IcoSwap = () => (<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round"><path d="M7 4v13M7 17l-3-3M7 17l3-3M17 20V7M17 7l-3 3M17 7l3 3" /></svg>);
const IcoWifi = () => (<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><path d="M2.5 9a15 15 0 0 1 19 0M5.5 12.5a10 10 0 0 1 13 0M8.5 16a5 5 0 0 1 7 0" /><circle cx="12" cy="19.5" r="1.2" fill="currentColor" stroke="none" /></svg>);
const IcoPhone = () => (<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><rect x="7" y="2.5" width="10" height="19" rx="2" /><path d="M11 18.5h2" /></svg>);
const IcoClock = () => (<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><circle cx="12" cy="12" r="9" /><path d="M12 7v5l3 2" /></svg>);
const IcoLock = () => (<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><rect x="4" y="11" width="16" height="10" rx="2" /><path d="M8 11V7a4 4 0 0 1 8 0v4" /></svg>);
const IcoUser = () => (<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><circle cx="12" cy="8" r="4" /><path d="M4 21a8 8 0 0 1 16 0" /></svg>);
const IcoDownload = () => (<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M12 3v12M7 11l5 5 5-5M4 21h16" /></svg>);

// One card section: tinted icon chip + title + right-side pill.
function cardSection(icon: ReactNode, iconClass: string, title: string, pill: ReactNode, children: ReactNode, extraClass = "") {
  return (<div className={"card " + extraClass}>
    <div className="card-head"><span className={"chip-icon " + iconClass}>{icon}</span><span className="card-title">{title}</span>{pill}</div>
    {children}
  </div>);
}

// Designed empty state inside a card (dashed area, small icon, muted text).
function emptyBox(icon: ReactNode, text: string) {
  return (<div className="empty-box">{icon}<p>{text}</p></div>);
}

// File-type chip from a file name (blue PDF, green image, purple video,
// amber archive, grey fallback). `isDir` means a shared folder (→ ZIP).
function fileChip(name: string, isDir: boolean) {
  if (isDir) return <span className="type-chip dir">ZIP</span>;
  const ext = (name.split(".").pop() ?? "").toLowerCase();
  if (ext === "pdf") return <span className="type-chip pdf">PDF</span>;
  if (["jpg", "jpeg", "png", "gif", "webp", "bmp"].includes(ext))
    return <span className="type-chip jpg">{ext === "jpeg" ? "JPG" : ext.toUpperCase()}</span>;
  if (["mp4", "mkv", "mov", "avi", "webm"].includes(ext))
    return <span className="type-chip mp4">{ext.toUpperCase()}</span>;
  if (["zip", "rar", "7z", "tar", "gz"].includes(ext))
    return <span className="type-chip zip">{ext.toUpperCase()}</span>;
  return <span className="type-chip">{ext ? ext.toUpperCase().slice(0, 4) : "FILE"}</span>;
}

// Device type label derived from the server's UA/peer device name
// ("Android device", "Windows PC", …). Peer names carry no type.
function deviceType(name: string): string {
  if (/android/i.test(name)) return "Android";
  if (/iphone/i.test(name)) return "iPhone";
  if (/windows/i.test(name)) return "Windows PC";
  if (/mac/i.test(name)) return "Mac";
  if (/linux/i.test(name)) return "Linux PC";
  if (/mobile/i.test(name)) return "Mobile device";
  return "";
}

// Soft circular avatar: phone glyph for phones, "PC" otherwise.
function deviceAvatar(name: string) {
  if (/android|iphone|mobile/i.test(name))
    return <span className="avatar green"><IcoPhone /></span>;
  return <span className="avatar">PC</span>;
}

function statusPill(status: string) {
  switch (status) {
    case "downloading": return <span className="pill soft-blue">Downloading</span>;
    case "uploading": return <span className="pill soft-blue">Uploading</span>;
    case "done": return <span className="pill green">Done</span>;
    case "waiting_approval": return <span className="pill amber">Waiting approval</span>;
    case "cancelled": return <span className="pill grey">Cancelled</span>;
    case "failed": return <span className="pill grey">Failed</span>;
    case "rejected": return <span className="pill grey">Rejected</span>;
    default: return <span className="pill grey">{status}</span>;
  }
}

export default function App() {
  const [view, setView] = useState<"send" | "receive" | "settings">("send");
  const [info, setInfo] = useState<ServerInfo | null>(null);
  const [shared, setShared] = useState<SharedFile[]>([]);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [peers, setPeers] = useState<Peer[]>([]);
  const [connected, setConnected] = useState<ConnectedDevice[]>([]);
  const [transfers, setTransfers] = useState<Transfer[]>([]);
  const [settings, setSettings] = useState<Settings>({ port_mode: "auto", custom_port: 8080, download_dir: "", pin_enabled: true, approval_required: true });
  const [pending, setPending] = useState<PendingBatch[]>([]);
  // Approval modal (v1.0.10): opens once when a NEW batch first
  // appears; dismissed batch ids never re-open it in this session.
  const [modalBatchId, setModalBatchId] = useState<string | null>(null);
  const seenBatchIdsRef = useRef<Set<string>>(new Set());
  const dismissedBatchIdsRef = useRef<Set<string>>(new Set());
  const [qr, setQr] = useState("");
  const [dragOver, setDragOver] = useState(false);
  const [msg, setMsg] = useState("");
  const toastTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  // In-app auto-update (groundwork): silent check shortly after launch;
  // any failure (offline, no release yet, placeholder endpoint) is
  // silent. "Later" suppresses the automatic prompt for this session;
  // a manual check in Settings can still show the dialog.
  const [update, setUpdate] = useState<Update | null>(null);
  const [updateBusy, setUpdateBusy] = useState(false);
  const [updateNote, setUpdateNote] = useState("");
  const updateDismissedRef = useRef(false);
  const checkForUpdates = useCallback(async (manual: boolean) => {
    try {
      const u = await check();
      if (u) {
        if (manual || !updateDismissedRef.current) setUpdate(u);
        else u.close();
      } else if (manual) {
        setUpdateNote("You are on the latest version.");
      }
    } catch {
      if (manual) setUpdateNote("Could not check for updates (offline?).");
    }
  }, []);
  useEffect(() => {
    const t = setTimeout(() => { void checkForUpdates(false); }, 5000);
    return () => clearTimeout(t);
  }, [checkForUpdates]);
  function dismissUpdate() {
    update?.close();
    setUpdate(null);
    updateDismissedRef.current = true;
  }
  async function installUpdate() {
    if (!update) return;
    setUpdateBusy(true);
    try {
      await update.downloadAndInstall();
      await relaunch();
    } catch {
      setUpdateBusy(false);
      showToast("Update download failed — try again later");
    }
  }

  // Floating toast, bottom-right, auto-hides after 2 seconds.
  const showToast = useCallback((text: string) => {
    setMsg(text);
    if (toastTimer.current) clearTimeout(toastTimer.current);
    toastTimer.current = setTimeout(() => setMsg(""), 2000);
  }, []);
  useEffect(() => () => { if (toastTimer.current) clearTimeout(toastTimer.current); }, []);

  const refresh = useCallback(async () => {
    try {
      setInfo(await invoke<ServerInfo>("get_server_info"));
      setShared(await invoke<SharedFile[]>("list_shared_files"));
      setHistory(await invoke<HistoryEntry[]>("get_history"));
      setPeers(await invoke<Peer[]>("get_peers"));
      setSettings(await invoke<Settings>("get_settings"));
    } catch (e) {
      showToast("Could not reach the app backend");
      void e;
    }
  }, [showToast]);

  // Live data (v1.0.5): transfers + connected devices poll every 1s so
  // progress bars and speeds visibly move; the rest refreshes every 3s.
  // Pending approval batches (v1.0.6/v1.0.10) ride the same poll; a
  // newly seen batch raises a toast so the user notices incoming files.
  const refreshLive = useCallback(async () => {
    try {
      setTransfers(await invoke<Transfer[]>("get_transfers"));
      setConnected(await invoke<ConnectedDevice[]>("get_connected_devices"));
      const p = await invoke<PendingBatch[]>("get_pending_batches");
      const prev = seenBatchIdsRef.current;
      if (p.some((x) => !prev.has(x.batch_id))) showToast("New files waiting for approval");
      p.forEach((x) => prev.add(x.batch_id));
      setPending(p);
    } catch {
      /* backend briefly unreachable — keep the last values */
    }
  }, [showToast]);

  // Approval modal (v1.0.10): open once for a new batch that was never
  // dismissed; close automatically when its batch is fully resolved.
  const modalBatch = pending.find((b) => b.batch_id === modalBatchId) ?? null;
  useEffect(() => {
    if (modalBatchId) return;
    const fresh = pending.find((b) => !dismissedBatchIdsRef.current.has(b.batch_id));
    if (fresh) setModalBatchId(fresh.batch_id);
  }, [pending, modalBatchId]);
  useEffect(() => {
    if (modalBatchId && !pending.some((b) => b.batch_id === modalBatchId)) setModalBatchId(null);
  }, [pending, modalBatchId]);
  function dismissModal() {
    if (modalBatchId) dismissedBatchIdsRef.current.add(modalBatchId);
    setModalBatchId(null);
  }

  useEffect(() => { refresh(); const t = setInterval(refresh, 3000); return () => clearInterval(t); }, [refresh]);
  useEffect(() => { refreshLive(); const t = setInterval(refreshLive, 1000); return () => clearInterval(t); }, [refreshLive]);

  useEffect(() => {
    if (!info) return;
    QRCode.toDataURL(info.link, { width: 220, margin: 1, color: { dark: "#111827", light: "#ffffff" } })
      .then(setQr).catch(() => setQr(""));
  }, [info?.link]);

  async function addPaths(paths: string[]) {
    if (!paths.length) return;
    await invoke("add_shared_files", { paths });
    showToast(paths.length === 1 ? "File added" : `${paths.length} files added`);
    refresh();
  }

  async function pickFiles() {
    const picked = await open({ multiple: true, title: "Choose files to share" });
    if (!picked) return;
    const arr = Array.isArray(picked) ? picked : [picked];
    addPaths(arr as string[]);
  }

  async function pickFolder() {
    const picked = await invoke<string | null>("choose_folder");
    if (picked) addPaths([picked]);
  }

  // NOTE: a dropped File object in Tauri's WebView2/Chromium has NO `.path`
  // property (that is Electron-only), so the HTML5 DataTransfer path is
  // always empty here. Real filesystem paths only come from Tauri's native
  // drag-drop event (getCurrentWebview().onDragDropEvent), registered below.
  // The HTML5 onDrop on the dropzone is kept only as a visual fallback and
  // does nothing when no path is available — the native event handles it.
  async function onDrop(e: React.DragEvent) {
    e.preventDefault(); setDragOver(false);
    const files = Array.from(e.dataTransfer.files).map((f: any) => f.path).filter(Boolean);
    if (files.length) addPaths(files as string[]);
  }

  // Native drag & drop (primary path): Tauri fires this window-wide, so a
  // drop anywhere on the app window works, not only exactly on the dropzone.
  const addPathsRef = useRef(addPaths);
  addPathsRef.current = addPaths;
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    const prevent = (e: DragEvent) => { e.preventDefault(); };
    window.addEventListener("dragover", prevent);
    window.addEventListener("drop", prevent);
    (async () => {
      try {
        unlisten = await getCurrentWebview().onDragDropEvent((event) => {
          const payload = event.payload;
          if (payload.type === "enter" || payload.type === "over") {
            setDragOver(true);
          } else if (payload.type === "leave") {
            setDragOver(false);
          } else if (payload.type === "drop") {
            setDragOver(false);
            if (payload.paths.length) void addPathsRef.current(payload.paths);
          }
        });
      } catch {
        if (!cancelled) showToast("Drag & drop is unavailable — use Browse");
      }
    })();
    return () => {
      cancelled = true;
      window.removeEventListener("dragover", prevent);
      window.removeEventListener("drop", prevent);
      if (unlisten) unlisten();
    };
  }, [showToast]);

  async function copyLink() {
    if (!info) return;
    await navigator.clipboard.writeText(info.link).catch(() => {});
    showToast("Link copied");
  }

  async function regenPin() {
    const pin = await invoke<string>("regenerate_pin");
    setInfo((i) => (i ? { ...i, pin, link: `http://${i.lan_ip}:${i.port}/?pin=${pin}` } : i));
    showToast("New PIN generated");
  }

  // Retry starting the server after a port-busy error (v1.0.12): the
  // server state is polled every 3s, so the banner clears itself once
  // the bind succeeds; refresh once more right away for feedback.
  async function retryServer() {
    try {
      await invoke("retry_server");
      showToast("Retrying…");
      setTimeout(() => refresh(), 800);
    } catch { showToast("Could not retry"); }
  }

  async function saveSettings(next: Settings) {
    setSettings(next);
    await invoke("save_settings", { settings: next });
    showToast("Settings saved");
  }

  async function chooseDownloadDir() {
    const dir = await invoke<string | null>("choose_download_folder");
    if (dir) saveSettings({ ...settings, download_dir: dir });
  }

  async function openDownloadFolder() {
    if (!info) return;
    try {
      await invoke("open_folder", { path: info.download_dir });
    } catch {
      showToast("Could not open the folder");
    }
  }

  // Top row shared by the Send and Receive views (v1.0.10, Item 1):
  // QR box on the left, Connected devices panel on the right, same
  // height. One helper so the two views cannot drift apart again.
  function topRow() {
    return (
      <div className="top-row">
        <div className="qr-box">
          {qr ? <img src={qr} alt="QR code to connect" width={150} height={150} /> : <div className="qr-ph">QR</div>}
        </div>
        {connectedPanel()}
      </div>
    );
  }

  const totalShared = shared.reduce((a, f) => a + f.size, 0);
  const activeCount = transfers.filter((t) => t.status === "uploading" || t.status === "downloading").length;

  // One transfer row: name + status pill, progress bar, "45% · 12.4 MB/s"
  // (v1.0.5). Used in both the Send view and the Receive view; the card
  // wrapper (header + pill) is added by the caller. The bar is green
  // once a transfer is done (v1.0.8 mockup).
  function transferList(list: Transfer[]) {
    if (list.length === 0) return emptyBox(<IcoSwap />, "No active transfers.");
    return (<>{list.map((t) => {
      // v1.0.6: when the size is only an estimate, clamp the shown
      // percent to 99% until the transfer actually ends (100%).
      let pct = t.size > 0 ? Math.min(100, Math.round((t.transferred / t.size) * 100)) : 0;
      if (t.size_estimate && t.status === "uploading") pct = Math.min(99, pct);
      const speed = t.speed_bps > 0 ? fmtSpeed(t.speed_bps) : "—";
      const meta = t.size > 0
        ? `${fmt(t.transferred)} / ${fmt(t.size)} · ${pct}% · ${speed}`
        : `${fmt(t.transferred)} · ${speed}`;
      return (
        <div className="titem" key={t.id}>
          <div className="trow"><span className="fname">{t.name}</span>{statusPill(t.status)}
            {t.status === "uploading" && <button onClick={async () => { await invoke("cancel_transfer", { id: t.id }); refreshLive(); }}>Cancel</button>}</div>
          {t.size > 0
            ? <div className="prog"><i style={{ width: `${pct}%`, background: t.status === "done" ? "#16a34a" : undefined }} /></div>
            : <div className="prog indet"><i /></div>}
          <div className="tmeta">{meta}</div>
        </div>);
    })}</>);
  }

  // Connected devices panel beside the QR code (v1.0.9, approved
  // mockup). Same card language, but narrow (~222px), so the pill
  // sits on the name line only and the "IP · type" sub-line runs
  // clear underneath. The list scrolls internally if it outgrows
  // the QR box height; the panel never grows taller than the QR.
  function connectedPanel() {
    return (
      <div className="card conn-panel">
        <div className="card-head"><span className="chip-icon green"><span className="dot" /></span><span className="card-title">Connected devices</span>{connected.length ? <span className="pill green">{connected.length}</span> : null}</div>
        <div className="conn-list">
          {connected.length === 0 && emptyBox(<IcoPhone />, "No device connected yet.")}
          {connected.map((c) => (
            <div className="conn-row" key={c.ip}>{deviceAvatar(c.name)}
              <div className="conn-main">
                <div className="conn-line"><span className="fname">{c.name}</span><span className="pill green sm">Connected</span></div>
                <span className="sub">{c.ip}{deviceType(c.name) ? ` · ${deviceType(c.name)}` : ""}</span>
              </div>
            </div>
          ))}
        </div>
      </div>
    );
  }

  // Incoming files waiting for approval (v1.0.6, grouped into batches
  // in v1.0.10). One card per batch — one Upload action from a phone —
  // with the file list, per-file cancel, and a single Accept/Reject all.
  // Shown in both the Send view and the Receive view; hidden when empty.
  async function approveBatch(batchId: string) {
    try {
      const names = await invoke<string[]>("approve_batch", { batchId });
      showToast(names.length > 1 ? `${names.length} files approved and saved` : "File approved and saved");
    } catch { showToast("Could not approve the files"); }
    refreshLive();
  }
  async function rejectBatch(batchId: string) {
    try {
      await invoke("reject_batch", { batchId });
      showToast("Files rejected");
    } catch { showToast("Could not reject the files"); }
    refreshLive();
  }
  async function cancelPendingFile(id: string) {
    try {
      await invoke("cancel_pending_file", { id });
      showToast("File cancelled");
    } catch { showToast("Could not cancel the file"); }
    refreshLive();
  }
  function pendingSection() {
    if (pending.length === 0) return null;
    return pending.map((b) => cardSection(<IcoClock />, "amber", "Incoming files — approval needed",
      <span className="pill amber">{b.files.length}</span>,
      <>
        <div className="psub">From {b.sender_name} · {b.sender_ip} · {b.time}</div>
        {b.files.map((p) => (
          <div className="crow" key={p.id}>{fileChip(p.name, false)}
            <span className="fname">{p.name}<span className="sub">{fmt(p.size)}</span></span>
            <button className="xbtn" aria-label="Cancel this file" onClick={() => cancelPendingFile(p.id)}>×</button></div>
        ))}
        <div className="prow"><button className="primary" onClick={() => approveBatch(b.batch_id)}>
          {b.files.length > 1 ? `Accept all (${b.files.length})` : "Accept"}</button>
          <button onClick={() => rejectBatch(b.batch_id)}>{b.files.length > 1 ? "Reject all" : "Reject"}</button></div>
      </>, "pending"));
  }

  return (
    <div className="app">
      <div className="scroll">
      <header>
        <div className="brand"><img src={iconUrl} className="logo-img" alt="Kanekt icon" /><strong>Kanekt</strong></div>
        {view === "settings"
          ? <button className="nav-btn icon-only" onClick={() => setView("send")} aria-label="Home"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /><polyline points="9 22 9 12 15 12 15 22" /></svg></button>
          : <button className="nav-btn icon-only" onClick={() => setView("settings")} aria-label="Settings"><svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z" /></svg></button>}
      </header>

      {view !== "settings" && (
        <section className="connect">
          {info?.server_error ? (
            <div className="error-box" role="alert">
              <p>{info.server_error}</p>
              <button className="primary" onClick={retryServer}>Retry</button>
            </div>
          ) : (
            <>
              {topRow()}
              <div className="link-row"><input readOnly value={info?.link ?? "Starting server…"} /><button className="primary" onClick={copyLink}>Copy</button></div>
            </>
          )}
          <div className="pin-row"><span className="pin-label">PIN</span><span className="pin">{info?.pin ?? "······"}</span><button className="link-btn" onClick={regenPin}>Regenerate</button></div>
          <div className="tabs">
            <button className={view === "send" ? "on" : ""} onClick={() => setView("send")}>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4"><path d="M12 19V5M5 12l7-7 7 7" /></svg>Send</button>
            <button className={view === "receive" ? "on" : ""} onClick={() => setView("receive")}>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4"><path d="M12 5v14M19 12l-7 7-7-7" /></svg>Receive</button>
          </div>
        </section>
      )}

      {msg && <div className="toast"><span className="toast-check">✓</span>{msg}</div>}

      {view === "send" && (
        <section>
          <div className={"dropzone" + (dragOver ? " over" : "")}
            onDragOver={(e) => { e.preventDefault(); setDragOver(true); }}
            onDragLeave={() => setDragOver(false)} onDrop={onDrop}>
            <svg className="up-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8"><path d="M12 16V4M7 9l5-5 5 5M4 20h16" /></svg>
            <p className="drop-title">Drop files here</p>
            <div><button className="primary" onClick={pickFiles}>Browse Files</button> <button onClick={pickFolder}>Browse Folder</button></div>
          </div>
          {cardSection(<IcoFolder />, "", "Shared files",
            shared.length ? <span className="pill blue">{shared.length}</span> : null,
            <>
              {shared.length === 0 && emptyBox(<IcoFolder />, "No files shared yet.")}
              {shared.map((f) => (
                <div className="crow" key={f.id}>{fileChip(f.name, f.is_dir)}
                  <span className="fname">{f.name}{f.is_dir ? " (folder → ZIP)" : ""}<span className="sub">Shared</span></span>
                  <span className="size">{fmt(f.size)}</span>
                  <button className="xbtn" aria-label="Remove shared file" onClick={async () => { await invoke("remove_shared_file", { id: f.id }); refresh(); }}>×</button></div>
              ))}
              {shared.length > 0 && <button onClick={async () => { await invoke("clear_shared_files"); refresh(); }}>Clear all ({fmt(totalShared)})</button>}
            </>)}
          {pendingSection()}
          {cardSection(<IcoSwap />, "", "Active transfers",
            activeCount > 0 ? <span className="pill blue">{activeCount} active</span> : null,
            transferList(transfers))}
          {cardSection(<IcoWifi />, "", "Nearby devices", null,
            <>
              {peers.length === 0 && emptyBox(<IcoWifi />, "No other Kanekt device found.")}
              {peers.map((p) => (
                <div className="crow" key={p.ip}><span className="avatar">PC</span>
                  <span className="fname">{p.name}<span className="sub">{p.ip}:{p.port} · seen {p.last_seen}</span></span>
                  <button className="linklike" onClick={() => window.open(`http://${p.ip}:${p.port}/`, "_blank")}>Connect</button></div>
              ))}
            </>)}
        </section>
      )}

      {view === "receive" && (
        <section>
          {pendingSection()}
          {cardSection(<IcoSwap />, "", "Active transfers",
            <span className="head-actions">
              <button className="icon-btn" title="Open download folder" aria-label="Open download folder" onClick={openDownloadFolder}><IcoFolder /></button>
              {activeCount > 0 ? <span className="pill blue">{activeCount} active</span> : null}
            </span>,
            transferList(transfers))}
        </section>
      )}

      {view === "settings" && (
        <section>
          {cardSection(<IcoWifi />, "", "Connection", null,
            <>
              <label className="field"><span className="flabel">Port mode</span>
                <select value={settings.port_mode} onChange={(e) => saveSettings({ ...settings, port_mode: e.target.value })}>
                  <option value="auto">Auto (8080)</option><option value="custom">Custom</option>
                </select></label>
              {settings.port_mode === "custom" && (
                <label className="field"><span className="flabel">Custom port</span>
                  <input type="number" min={1024} max={65535} value={settings.custom_port}
                    onChange={(e) => saveSettings({ ...settings, custom_port: Number(e.target.value) || 8080 })} /></label>
              )}
              <p className="hint">Port changes apply after restarting the app.</p>
            </>)}
          {cardSection(<IcoFolder />, "", "Files", null,
            <div className="crow"><span className="fname">{settings.download_dir || info?.download_dir || "Not set"}<span className="sub">Download folder</span></span>
              <button onClick={chooseDownloadDir}>Choose…</button></div>)}
          {cardSection(<IcoLock />, "", "Security", null,
            <>
              <label className="field"><span className="flabel">Require PIN</span>
                <input type="checkbox" checked={settings.pin_enabled} onChange={(e) => saveSettings({ ...settings, pin_enabled: e.target.checked })} /></label>
              <label className="field"><span className="flabel">Require approval for incoming files</span>
                <input type="checkbox" checked={settings.approval_required} onChange={(e) => saveSettings({ ...settings, approval_required: e.target.checked })} /></label>
            </>)}
          {cardSection(<IcoDownload />, "", "Updates", null,
            <div className="crow"><span className="fname">Check for updates<span className="sub">{updateNote || "Updates come from GitHub Releases"}</span></span>
              <button onClick={() => { setUpdateNote(""); void checkForUpdates(true); }}>Check now</button></div>)}
          {cardSection(<IcoClock />, "", "History",
            history.length ? <span className="pill blue">{history.length}</span> : null,
            <>
              {history.length === 0 && emptyBox(<IcoClock />, "No transfers yet.")}
              {history.map((h) => (
                <div className="crow" key={h.id}><span className="fname">{h.name}<span className="sub">{h.direction} · {h.peer} · {h.time} · {h.status}</span></span><span className="size">{fmt(h.size)}</span></div>
              ))}
              {history.length > 0 && <button onClick={async () => { await invoke("clear_history"); refresh(); }}>Clear history</button>}
            </>)}
          {cardSection(<IcoUser />, "", "Know about Developer", null,
            <>
              <div className="dev-name">MD ANIK BISWAS</div>
              <div className="dev-role">Founder &amp; CTO, Codex Solutions</div>
              <a className="dev-mail" href="mailto:contact@anikbiswas.pro.bd">contact@anikbiswas.pro.bd</a>
            </>)}
        </section>
      )}
      </div>
      <footer>Kanekt 1.0.13 - © MD ANIK BISWAS</footer>
      {update && (
        <div className="modal-overlay" onClick={(e) => { if (e.target === e.currentTarget) dismissUpdate(); }}>
          <div className="modal" role="dialog" aria-label="Update available">
            <div className="modal-head"><span className="chip-icon"><IcoDownload /></span><span className="card-title">Kanekt {update.version} available</span><button className="xbtn" aria-label="Close" onClick={dismissUpdate}>×</button></div>
            <div className="psub">You are on {update.currentVersion}. A new version is available from GitHub.</div>
            {update.body ? <div className="upnotes">{update.body}</div> : null}
            <div className="prow"><button className="primary" disabled={updateBusy} onClick={installUpdate}>{updateBusy ? "Downloading…" : "Update now"}</button>
              <button disabled={updateBusy} onClick={dismissUpdate}>Later</button></div>
          </div>
        </div>
      )}
      {modalBatch && (
        <div className="modal-overlay" onClick={(e) => { if (e.target === e.currentTarget) dismissModal(); }}>
          <div className="modal" role="dialog" aria-label="Incoming files waiting for approval">
            <div className="modal-head"><span className="chip-icon amber"><IcoClock /></span><span className="card-title">Incoming files — approval needed</span><button className="xbtn" aria-label="Close" onClick={dismissModal}>×</button></div>
            <div className="psub">From {modalBatch.sender_name} · {modalBatch.sender_ip} · {modalBatch.time}</div>
            {modalBatch.files.map((p) => (
              <div className="crow" key={p.id}>{fileChip(p.name, false)}
                <span className="fname">{p.name}<span className="sub">{fmt(p.size)}</span></span>
                <button className="xbtn" aria-label="Cancel this file" onClick={() => cancelPendingFile(p.id)}>×</button></div>
            ))}
            <div className="prow"><button className="primary" onClick={() => approveBatch(modalBatch.batch_id)}>
              {modalBatch.files.length > 1 ? `Accept all (${modalBatch.files.length})` : "Accept"}</button>
              <button onClick={() => rejectBatch(modalBatch.batch_id)}>{modalBatch.files.length > 1 ? "Reject all" : "Reject"}</button></div>
          </div>
        </div>
      )}
    </div>
  );
}
