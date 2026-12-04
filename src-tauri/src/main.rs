#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod discovery;
mod receiver;
mod server;

pub use receiver::RECEIVER_HTML;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::{TrayIconBuilder, TrayIconEvent},
    Manager,
};
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SharedFile {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
    pub zip_path: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct HistoryEntry {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub direction: String,
    pub peer: String,
    pub time: String,
    pub status: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Peer {
    pub name: String,
    pub ip: String,
    pub port: u16,
    pub last_seen: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct TransferInfo {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub transferred: u64,
    pub status: String,
    pub direction: String,
    /// Live transfer speed in bytes/second (v1.0.5).
    #[serde(default)]
    pub speed_bps: u64,
    /// Unix epoch seconds when the transfer reached a terminal status
    /// (done/cancelled/failed/rejected); 0 while still active (v1.0.6).
    /// Finished entries are pruned 120s after finishing.
    #[serde(default)]
    pub finished_at: u64,
    /// True when `size` is only an estimate (derived from the request
    /// Content-Length fallback, not the X-Kanekt-File-Size header) —
    /// the UI clamps the shown percent to 99% until it ends (v1.0.6).
    #[serde(default)]
    pub size_estimate: bool,
}

/// One file inside an incoming send request (v1.0.11, metadata-first):
/// only name + size are known — NO bytes have arrived yet.
/// status: "pending" | "approved" | "skipped" | "received" | "rejected".
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct PendingFile {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub status: String,
}

/// An incoming send request (v1.0.11): the phone sends metadata FIRST
/// (file names + sizes) and waits; file bytes are only uploaded after
/// the PC user approves. Nothing is stored on disk before approval.
/// status: "pending" | "approved" | "rejected" | "cancelled".
/// created_at: unix seconds the request arrived (pending requests older
/// than 10 min expire); resolved_at: when it was decided (entries are
/// pruned 10 min after resolution).
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct PendingRequest {
    pub id: String,
    pub batch_id: String,
    pub sender_name: String,
    pub sender_ip: String,
    pub time: String,
    pub status: String,
    pub files: Vec<PendingFile>,
    pub created_at: u64,
    pub resolved_at: u64,
}

/// One approval batch (v1.0.10, backed by send requests in v1.0.11):
/// all files a phone sent in a single Upload action, grouped so the
/// app shows one entry with a file list and a single Accept/Reject.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct PendingBatch {
    pub batch_id: String,
    pub sender_name: String,
    pub sender_ip: String,
    pub time: String,
    pub files: Vec<PendingFile>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ConnectedDevice {
    pub ip: String,
    pub name: String,
    /// Unix epoch seconds of the last authenticated request (v1.0.5).
    pub last_seen: u64,
}

/// This PC's readable name (v1.0.5): Windows COMPUTERNAME, else HOSTNAME,
/// else a fallback. Shown on the receiver page as "Connected to <name>".
pub fn device_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "This PC".into())
}

fn default_approval_required() -> bool {
    true
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Settings {
    pub port_mode: String, // "auto" | "custom"
    pub custom_port: u16,
    pub download_dir: String,
    pub pin_enabled: bool,
    /// Incoming uploads from a phone/browser need the user's approval
    /// in the app before they are saved (v1.0.6). Defaults to true;
    /// older settings.json files without this key keep working.
    #[serde(default = "default_approval_required")]
    pub approval_required: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            port_mode: "auto".into(),
            custom_port: 8080,
            download_dir: String::new(),
            pin_enabled: true,
            approval_required: true,
        }
    }
}

#[derive(Clone, Serialize)]
pub struct ServerInfo {
    pub lan_ip: String,
    pub port: u16,
    pub link: String,
    pub pin: String,
    pub pin_enabled: bool,
    pub download_dir: String,
    /// Server bind failure message (v1.0.12); null while the server is
    /// listening. The UI shows this instead of the QR/link.
    pub server_error: Option<String>,
}

pub struct Inner {
    pub lan_ip: String,
    pub port: u16,
    pub pin: String,
    pub settings: Settings,
    pub download_dir: PathBuf,
    pub shared: Vec<SharedFile>,
    pub history: Vec<HistoryEntry>,
    pub peers: Vec<Peer>,
    pub data_dir: PathBuf,
}

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<Mutex<Inner>>,
    pub transfers: Arc<Mutex<HashMap<String, TransferInfo>>>,
    pub cancelled: Arc<Mutex<HashSet<String>>>,
    /// Devices that made an authenticated request recently (v1.0.5),
    /// keyed by IP. Pruned (5 min) when listed.
    pub connected: Arc<Mutex<HashMap<String, ConnectedDevice>>>,
    /// Incoming send requests waiting for approval (v1.0.11,
    /// metadata-first): file names + sizes only — no bytes on disk
    /// before the user approves.
    pub pending_requests: Arc<Mutex<Vec<PendingRequest>>>,
    /// Last server bind failure (v1.0.12): Some(message) while the HTTP
    /// server could not bind its port, None once it is listening. The
    /// UI shows this instead of the QR/link so a dead server never
    /// looks like a working one.
    pub server_error: Arc<Mutex<Option<String>>>,
    /// True while a server task is starting or running (v1.0.12): the
    /// guard that lets a retry start the server exactly once, never
    /// twice.
    pub server_starting: Arc<AtomicBool>,
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl AppState {
    /// List transfers with two belt-and-braces corrections (v1.0.6):
    /// an entry with size>0 && transferred>=size that still says
    /// "downloading" is corrected to "done" (hyper/axum stops polling a
    /// body stream once Content-Length bytes are sent, so the stream's
    /// end is not always observed), and entries finished more than
    /// 120 seconds ago are dropped so done transfers do not pile up.
    pub fn list_transfers(&self) -> Vec<TransferInfo> {
        let now = now_secs();
        let mut map = self.transfers.lock().unwrap();
        for t in map.values_mut() {
            if t.status == "downloading"
                && t.size > 0
                && t.transferred >= t.size
            {
                t.status = "done".into();
                if t.finished_at == 0 {
                    t.finished_at = now;
                }
            }
        }
        map.retain(|_, t| t.finished_at == 0 || now.saturating_sub(t.finished_at) <= 120);
        map.values().cloned().collect()
    }

    /// Expire pending requests older than 10 minutes (v1.0.11): they
    /// become "rejected" so a polling phone stops waiting; entries
    /// resolved more than 10 minutes ago are dropped entirely.
    fn prune_requests(&self) {
        let now = now_secs();
        let mut list = self.pending_requests.lock().unwrap();
        for r in list.iter_mut() {
            if r.status == "pending" && now.saturating_sub(r.created_at) > 600 {
                r.status = "rejected".into();
                r.resolved_at = now;
            }
        }
        list.retain(|r| r.status == "pending" || now.saturating_sub(r.resolved_at) <= 600);
    }

    /// Record a new send request (v1.0.11): metadata only, no bytes.
    /// Returns the request id the phone polls and uploads under.
    pub fn add_send_request(
        &self,
        batch_id: String,
        sender_name: String,
        sender_ip: String,
        files: Vec<(String, u64)>,
    ) -> String {
        self.prune_requests();
        let id = uuid::Uuid::new_v4().to_string();
        let now = now_secs();
        let req = PendingRequest {
            id: id.clone(),
            batch_id,
            sender_name,
            sender_ip,
            time: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
            status: "pending".into(),
            files: files
                .into_iter()
                .map(|(name, size)| PendingFile {
                    id: uuid::Uuid::new_v4().to_string(),
                    name,
                    size,
                    status: "pending".into(),
                })
                .collect(),
            created_at: now,
            resolved_at: 0,
        };
        self.pending_requests.lock().unwrap().push(req);
        id
    }

    /// Look up a request by id (v1.0.11). Prunes expired requests first.
    pub fn get_send_request(&self, id: &str) -> Option<PendingRequest> {
        self.prune_requests();
        self.pending_requests
            .lock()
            .unwrap()
            .iter()
            .find(|r| r.id == id)
            .cloned()
    }

    /// Is this file approved for upload under this request (v1.0.11)?
    /// The request must be "approved" and the file listed "approved".
    /// Checked BEFORE any byte is streamed, so an unapproved upload
    /// can be refused with a 403 without saving anything.
    pub fn is_file_approved(&self, request_id: &str, name: &str) -> bool {
        self.prune_requests();
        let list = self.pending_requests.lock().unwrap();
        let Some(req) = list.iter().find(|r| r.id == request_id) else {
            return false;
        };
        req.status == "approved"
            && req.files.iter().any(|f| f.name == name && f.status == "approved")
    }

    /// Mark an approved file "received" after it was saved (v1.0.11),
    /// so the same name cannot be uploaded twice under one approval.
    /// Returns false when the file was not approved (any more).
    pub fn consume_approved_file(&self, request_id: &str, name: &str) -> bool {
        self.prune_requests();
        let mut list = self.pending_requests.lock().unwrap();
        let Some(req) = list.iter_mut().find(|r| r.id == request_id) else {
            return false;
        };
        if req.status != "approved" {
            return false;
        }
        let Some(f) = req
            .files
            .iter_mut()
            .find(|f| f.name == name && f.status == "approved")
        else {
            return false;
        };
        f.status = "received".into();
        true
    }

    /// Group pending requests into batches (v1.0.10, request-backed in
    /// v1.0.11), in first-arrival order. Only requests still "pending"
    /// and only their still-pending files are shown.
    pub fn pending_batches(&self) -> Vec<PendingBatch> {
        self.prune_requests();
        self.pending_requests
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.status == "pending")
            .map(|r| PendingBatch {
                batch_id: r.batch_id.clone(),
                sender_name: r.sender_name.clone(),
                sender_ip: r.sender_ip.clone(),
                time: r.time.clone(),
                files: r
                    .files
                    .iter()
                    .filter(|f| f.status == "pending")
                    .cloned()
                    .collect(),
            })
            .filter(|b| !b.files.is_empty())
            .collect()
    }

    /// Approve a whole batch (v1.0.11): the request becomes "approved"
    /// and every still-pending file in it is approved. No bytes move —
    /// none have arrived yet; the phone uploads them afterwards.
    pub fn approve_batch(&self, batch_id: &str) -> Result<Vec<String>, String> {
        let mut list = self.pending_requests.lock().unwrap();
        let Some(req) = list
            .iter_mut()
            .find(|r| r.batch_id == batch_id && r.status == "pending")
        else {
            return Err(format!("no pending batch {}", batch_id));
        };
        req.status = "approved".into();
        req.resolved_at = now_secs();
        let names: Vec<String> = req
            .files
            .iter_mut()
            .filter(|f| f.status == "pending")
            .map(|f| {
                f.status = "approved".into();
                f.name.clone()
            })
            .collect();
        Ok(names)
    }

    /// Reject a whole batch (v1.0.11).
    pub fn reject_batch(&self, batch_id: &str) -> Result<Vec<String>, String> {
        let mut list = self.pending_requests.lock().unwrap();
        let Some(req) = list
            .iter_mut()
            .find(|r| r.batch_id == batch_id && r.status == "pending")
        else {
            return Err(format!("no pending batch {}", batch_id));
        };
        req.status = "rejected".into();
        req.resolved_at = now_secs();
        let names: Vec<String> = req
            .files
            .iter_mut()
            .filter(|f| f.status == "pending")
            .map(|f| {
                f.status = "rejected".into();
                f.name.clone()
            })
            .collect();
        Ok(names)
    }

    /// Cancel ONE file inside a batch (v1.0.11): the file is marked
    /// "skipped" so the phone does not upload it. If it was the last
    /// pending file, the whole request becomes "rejected".
    pub fn cancel_pending_file(&self, id: &str) -> Result<String, String> {
        let mut list = self.pending_requests.lock().unwrap();
        let Some(req) = list
            .iter_mut()
            .find(|r| r.status == "pending" && r.files.iter().any(|f| f.id == id))
        else {
            return Err(format!("no pending file {}", id));
        };
        let name = req
            .files
            .iter_mut()
            .find(|f| f.id == id)
            .map(|f| {
                f.status = "skipped".into();
                f.name.clone()
            })
            .unwrap();
        if !req.files.iter().any(|f| f.status == "pending") {
            req.status = "rejected".into();
            req.resolved_at = now_secs();
        }
        Ok(name)
    }

    /// Cancel a whole request from the phone side (v1.0.11).
    pub fn cancel_send_request(&self, id: &str) -> Result<String, String> {
        let mut list = self.pending_requests.lock().unwrap();
        let Some(req) = list.iter_mut().find(|r| r.id == id) else {
            return Err(format!("no send request {}", id));
        };
        if req.status == "pending" {
            req.status = "cancelled".into();
            req.resolved_at = now_secs();
        }
        Ok(req.status.clone())
    }

    /// Approve the whole request containing one file (v1.0.11): the old
    /// single-file approve command, kept working — for a single-file
    /// request it is the same thing as approving the batch.
    pub fn approve_upload(&self, id: &str) -> Result<String, String> {
        let (batch_id, name) = {
            let list = self.pending_requests.lock().unwrap();
            let Some(req) = list
                .iter()
                .find(|r| r.status == "pending" && r.files.iter().any(|f| f.id == id))
            else {
                return Err(format!("no pending file {}", id));
            };
            let name = req.files.iter().find(|f| f.id == id).unwrap().name.clone();
            (req.batch_id.clone(), name)
        };
        self.approve_batch(&batch_id)?;
        Ok(name)
    }

    /// Reject the whole request containing one file (v1.0.11).
    pub fn reject_upload(&self, id: &str) -> Result<String, String> {
        let (batch_id, name) = {
            let list = self.pending_requests.lock().unwrap();
            let Some(req) = list
                .iter()
                .find(|r| r.status == "pending" && r.files.iter().any(|f| f.id == id))
            else {
                return Err(format!("no pending file {}", id));
            };
            let name = req.files.iter().find(|f| f.id == id).unwrap().name.clone();
            (req.batch_id.clone(), name)
        };
        self.reject_batch(&batch_id)?;
        Ok(name)
    }
}

impl AppState {
    pub fn record_history(&self, entry: HistoryEntry) {
        let (history, data_dir) = {
            let mut inner = self.inner.lock().unwrap();
            inner.history.insert(0, entry);
            inner.history.truncate(100);
            (inner.history.clone(), inner.data_dir.clone())
        };
        let _ = std::fs::write(
            data_dir.join("history.json"),
            serde_json::to_string_pretty(&history).unwrap_or_default(),
        );
    }
    fn save_settings_locked(&self, inner: &Inner) {
        let _ = std::fs::write(
            inner.data_dir.join("settings.json"),
            serde_json::to_string_pretty(&inner.settings).unwrap_or_default(),
        );
    }
}

fn gen_pin() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    format!("{:06}", rng.gen_range(0..1_000_000))
}

fn data_dir() -> PathBuf {
    // Portable first: <exe dir>/Kanekt-data. Fall back to cwd if exe dir
    // is not writable (e.g. Program Files). Never the registry.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join("Kanekt-data");
            if std::fs::create_dir_all(&candidate).is_ok() {
                return candidate;
            }
        }
    }
    let fallback = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("Kanekt-data");
    let _ = std::fs::create_dir_all(&fallback);
    fallback
}

/// The port the server must listen on (v1.0.12, strict): Auto is ALWAYS
/// 8080 — never a silent fallback to 8081/8082 when 8080 is busy — and
/// Custom is exactly the user's custom_port. If the chosen port cannot
/// be bound, the server stays stopped and reports the failure (see
/// server::serve) instead of serving somewhere else.
fn pick_port(settings: &Settings) -> u16 {
    if settings.port_mode == "custom" {
        return settings.custom_port;
    }
    8080
}

/// Start the HTTP server exactly once (v1.0.12): the AtomicBool guard
/// makes a retry (or a second start attempt) a no-op while a server
/// task is starting or running, so two servers can never listen at
/// once. The flag is cleared when serve() returns (bind failed or the
/// server stopped), so a later retry is allowed again.
fn spawn_server(state: &AppState, port: u16) {
    if state.server_starting.swap(true, Ordering::SeqCst) {
        return;
    }
    let s = state.clone();
    tauri::async_runtime::spawn(async move {
        server::serve(s.clone(), port).await;
        s.server_starting.store(false, Ordering::SeqCst);
    });
}

fn dir_size(path: &std::path::Path) -> u64 {
    let mut total = 0;
    if let Ok(entries) = std::fs::read_dir(path) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                total += dir_size(&p);
            } else {
                total += e.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    total
}

fn zip_folder(src: &std::path::Path, dest: &std::path::Path) -> std::io::Result<u64> {
    let file = std::fs::File::create(dest)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut stack: Vec<(PathBuf, PathBuf)> = vec![(src.to_path_buf(), PathBuf::new())];
    while let Some((dir, rel)) = stack.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let p = entry.path();
            let r = rel.join(entry.file_name());
            if p.is_dir() {
                zip.add_directory(r.to_string_lossy().as_ref(), options)?;
                stack.push((p, r));
            } else {
                zip.start_file(r.to_string_lossy().as_ref(), options)?;
                let mut f = std::fs::File::open(&p)?;
                std::io::copy(&mut f, &mut zip)?;
            }
        }
    }
    zip.finish()?;
    Ok(std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0))
}

// ---------- Tauri commands ----------

#[tauri::command]
fn get_server_info(state: tauri::State<AppState>) -> ServerInfo {
    let inner = state.inner.lock().unwrap();
    ServerInfo {
        lan_ip: inner.lan_ip.clone(),
        port: inner.port,
        link: format!("http://{}:{}/?pin={}", inner.lan_ip, inner.port, inner.pin),
        pin: inner.pin.clone(),
        pin_enabled: inner.settings.pin_enabled,
        download_dir: inner.download_dir.to_string_lossy().to_string(),
        server_error: state.server_error.lock().unwrap().clone(),
    }
}

/// Retry starting the server (v1.0.12): used by the "Retry" button in
/// the port-busy error banner. A no-op while a server is already
/// running — spawn_server's guard prevents a second listener.
#[tauri::command]
fn retry_server(state: tauri::State<AppState>) {
    let port = {
        let inner = state.inner.lock().unwrap();
        pick_port(&inner.settings)
    };
    spawn_server(&state, port);
}

#[tauri::command]
fn regenerate_pin(state: tauri::State<AppState>) -> String {
    let mut inner = state.inner.lock().unwrap();
    inner.pin = gen_pin();
    inner.pin.clone()
}

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> Settings {
    state.inner.lock().unwrap().settings.clone()
}

#[tauri::command]
fn save_settings(state: tauri::State<AppState>, settings: Settings) -> Result<(), String> {
    let mut inner = state.inner.lock().unwrap();
    inner.settings = settings.clone();
    if !settings.download_dir.is_empty() {
        inner.download_dir = PathBuf::from(&settings.download_dir);
    }
    state.save_settings_locked(&inner);
    // v1.0.12: if the server is down (e.g. the port was busy), a
    // settings change is the user's way of fixing it — retry with the
    // new port (e.g. switching to a free Custom port). No-op while a
    // server is already running.
    let port = pick_port(&inner.settings);
    let had_error = state.server_error.lock().unwrap().is_some();
    drop(inner);
    if had_error {
        spawn_server(&state, port);
    }
    Ok(())
}

#[tauri::command]
fn list_shared_files(state: tauri::State<AppState>) -> Vec<SharedFile> {
    state.inner.lock().unwrap().shared.clone()
}

#[tauri::command]
fn add_shared_files(state: tauri::State<AppState>, paths: Vec<String>) -> Vec<SharedFile> {
    let mut added = Vec::new();
    let data_dir = state.inner.lock().unwrap().data_dir.clone();
    let cache = data_dir.join("cache");
    let _ = std::fs::create_dir_all(&cache);
    for p in paths {
        let path = PathBuf::from(&p);
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".into());
        if !path.exists() {
            continue;
        }
        let is_dir = path.is_dir();
        let (size, zip_path) = if is_dir {
            let id = uuid::Uuid::new_v4().to_string();
            let dest = cache.join(format!("{}.zip", id));
            match zip_folder(&path, &dest) {
                Ok(s) => (s, Some(dest.to_string_lossy().to_string())),
                Err(_) => (dir_size(&path), None),
            }
        } else {
            (
                std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
                None,
            )
        };
        let entry = SharedFile {
            id: uuid::Uuid::new_v4().to_string(),
            name: if is_dir { format!("{}.zip", name) } else { name },
            path: p,
            size,
            is_dir,
            zip_path,
        };
        added.push(entry.clone());
        state.inner.lock().unwrap().shared.push(entry);
    }
    added
}

#[tauri::command]
fn remove_shared_file(state: tauri::State<AppState>, id: String) {
    let mut inner = state.inner.lock().unwrap();
    if let Some(pos) = inner.shared.iter().position(|f| f.id == id) {
        let f = inner.shared.remove(pos);
        if let Some(z) = f.zip_path {
            let _ = std::fs::remove_file(z);
        }
    }
}

#[tauri::command]
fn clear_shared_files(state: tauri::State<AppState>) {
    let mut inner = state.inner.lock().unwrap();
    for f in inner.shared.drain(..) {
        if let Some(z) = f.zip_path {
            let _ = std::fs::remove_file(z);
        }
    }
}

#[tauri::command]
fn get_history(state: tauri::State<AppState>) -> Vec<HistoryEntry> {
    state.inner.lock().unwrap().history.clone()
}

#[tauri::command]
fn clear_history(state: tauri::State<AppState>) {
    let mut inner = state.inner.lock().unwrap();
    inner.history.clear();
    let _ = std::fs::write(
        inner.data_dir.join("history.json"),
        "[]",
    );
}

#[tauri::command]
fn get_peers(state: tauri::State<AppState>) -> Vec<Peer> {
    state.inner.lock().unwrap().peers.clone()
}

#[tauri::command]
fn get_connected_devices(state: tauri::State<AppState>) -> Vec<ConnectedDevice> {
    // Prune entries not seen for 5 minutes, then list, name-sorted.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut map = state.connected.lock().unwrap();
    map.retain(|_, d| now.saturating_sub(d.last_seen) <= 300);
    let mut out: Vec<ConnectedDevice> = map.values().cloned().collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[tauri::command]
fn get_transfers(state: tauri::State<AppState>) -> Vec<TransferInfo> {
    state.list_transfers()
}

/// Grouped approvals (v1.0.10, request-backed in v1.0.11): one batch
/// per phone Upload action.
#[tauri::command]
fn get_pending_batches(state: tauri::State<AppState>) -> Vec<PendingBatch> {
    state.pending_batches()
}

#[tauri::command]
fn approve_batch(state: tauri::State<AppState>, batch_id: String) -> Result<Vec<String>, String> {
    state.approve_batch(&batch_id)
}

#[tauri::command]
fn reject_batch(state: tauri::State<AppState>, batch_id: String) -> Result<Vec<String>, String> {
    state.reject_batch(&batch_id)
}

#[tauri::command]
fn cancel_pending_file(state: tauri::State<AppState>, id: String) -> Result<String, String> {
    state.cancel_pending_file(&id)
}

#[tauri::command]
fn approve_upload(state: tauri::State<AppState>, id: String) -> Result<String, String> {
    state.approve_upload(&id)
}

#[tauri::command]
fn reject_upload(state: tauri::State<AppState>, id: String) -> Result<String, String> {
    state.reject_upload(&id)
}

/// Phone-side cancel of a whole send request (v1.0.11).
#[tauri::command]
fn cancel_send_request(state: tauri::State<AppState>, id: String) -> Result<String, String> {
    state.cancel_send_request(&id)
}

#[tauri::command]
fn cancel_transfer(state: tauri::State<AppState>, id: String) {
    state.cancelled.lock().unwrap().insert(id);
}

#[tauri::command]
fn choose_files(app: tauri::AppHandle) -> Vec<String> {
    use tauri_plugin_dialog::DialogExt;
    let mut paths = Vec::new();
    if let Some(p) = app
        .dialog()
        .file()
        .set_title("Choose files to share")
        .blocking_pick_files()
    {
        for f in p {
            if let Ok(p) = f.into_path() {
                paths.push(p.to_string_lossy().to_string());
            }
        }
    }
    paths
}

#[tauri::command]
fn choose_folder(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .set_title("Choose a folder to share")
        .blocking_pick_folder()
        .and_then(|f| f.into_path().ok())
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn choose_download_folder(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .set_title("Choose download folder")
        .blocking_pick_folder()
        .and_then(|f| f.into_path().ok())
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() {
    let data_dir = data_dir();
    let settings: Settings = std::fs::read_to_string(data_dir.join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let history: Vec<HistoryEntry> = std::fs::read_to_string(data_dir.join("history.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let lan_ip = local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".into());
    let port = pick_port(&settings);
    let download_dir = if settings.download_dir.is_empty() {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join("Downloads").join("Kanekt")
    } else {
        PathBuf::from(&settings.download_dir)
    };
    let _ = std::fs::create_dir_all(&download_dir);

    let state = AppState {
        inner: Arc::new(Mutex::new(Inner {
            lan_ip,
            port,
            // KANEKT_FIXED_PIN is a test/dev override so automated tests can
            // exercise the PIN-protected endpoints. Never set it in normal use.
            pin: std::env::var("KANEKT_FIXED_PIN").unwrap_or_else(|_| gen_pin()),
            settings,
            download_dir,
            shared: Vec::new(),
            history,
            peers: Vec::new(),
            data_dir: data_dir.clone(),
        })),
        transfers: Arc::new(Mutex::new(HashMap::new())),
        cancelled: Arc::new(Mutex::new(HashSet::new())),
        connected: Arc::new(Mutex::new(HashMap::new())),
        pending_requests: Arc::new(Mutex::new(Vec::new())),
        server_error: Arc::new(Mutex::new(None)),
        server_starting: Arc::new(AtomicBool::new(false)),
    };
    // Startup hygiene (v1.0.6): delete orphaned pending-upload temp files
    // left by a previous run — their in-memory pending entries are gone
    // after a restart, so the files would otherwise linger forever.
    {
        let pending_dir = data_dir.join("cache").join("pending");
        let _ = std::fs::remove_dir_all(&pending_dir);
        let _ = std::fs::create_dir_all(&pending_dir);
    }

    // v1.0.12, strict port: Auto is always 8080, Custom is exactly the
    // user's port — pick_port never scans for a free port anymore. If
    // the bind fails, serve() records the error and the UI shows it
    // instead of the QR/link; nothing listens anywhere else.
    spawn_server(&state, port);
    discovery::start_udp_discovery(state.clone());
    discovery::start_mdns_advertise(port);

    tauri::Builder::default()
        // Single instance (v1.0.12) — registered FIRST, as the plugin
        // docs require: a second instance must be detected before the
        // rest of setup runs. Closing the window only hides the app
        // to the tray, so a second Kanekt.exe click used to start a
        // whole second process (second tray icon, second server —
        // also the usual reason port 8080 was busy, see Item 1). Now
        // the second launch exits immediately and this callback
        // shows + focuses the already-running window instead.
        // NOTE (Linux): the plugin uses a D-Bus name, so it needs a
        // session bus; without one it logs a warning and launches
        // normally. On Windows it uses a named mutex instead.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        // Auto-update (groundwork): updater + process plugins. The
        // updater checks GitHub Releases (see plugins.updater in
        // tauri.conf.json); process is used to relaunch after an
        // update is installed. The updater only works for the
        // installed (NSIS) build, not the portable exe.
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_server_info,
            retry_server,
            regenerate_pin,
            get_settings,
            save_settings,
            list_shared_files,
            add_shared_files,
            remove_shared_file,
            clear_shared_files,
            get_history,
            clear_history,
            get_peers,
            get_connected_devices,
            get_transfers,
            get_pending_batches,
            approve_batch,
            reject_batch,
            cancel_pending_file,
            approve_upload,
            reject_upload,
            cancel_send_request,
            cancel_transfer,
            choose_files,
            choose_folder,
            choose_download_folder,
            open_folder
        ])
        .setup(|app| {
            // System tray: icon + Show/Quit menu; closing the window hides
            // Kanekt to the tray (server keeps running) instead of quitting.
            if let Some(icon) = app.default_window_icon().cloned() {
                let show = MenuItemBuilder::with_id("show", "Show Kanekt").build(app)?;
                let quit = MenuItemBuilder::with_id("quit", "Quit").build(app)?;
                let menu = MenuBuilder::new(app).items(&[&show, &quit]).build()?;
                TrayIconBuilder::with_id("main")
                    .icon(icon)
                    .menu(&menu)
                    .tooltip("Kanekt — local WiFi file transfer")
                    .on_menu_event(|app, event| match event.id().as_ref() {
                        "show" => {
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                        "quit" => app.exit(0),
                        _ => {}
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::DoubleClick { .. } = event {
                            let app = tray.app_handle();
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                    })
                    .build(app)?;
            }
            if let Some(window) = app.get_webview_window("main") {
                // Clamp the portrait window to the primary monitor so it
                // never runs off a short laptop screen (v1.0.4, Issue 1):
                // height = min(780, monitor height - 80), floor 620.
                if let Ok(Some(monitor)) = window.primary_monitor() {
                    let scale = window.scale_factor().unwrap_or(1.0);
                    let avail_h = (monitor.size().height as f64 / scale) - 80.0;
                    let h = avail_h.clamp(620.0, 780.0);
                    let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                        width: 440.0,
                        height: h,
                    }));
                }
                let hidden = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = hidden.hide();
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Kanekt");
}

