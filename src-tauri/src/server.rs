use crate::{device_name, AppState, ConnectedDevice, HistoryEntry, SharedFile, TransferInfo};
use axum::{
    body::Body,
    extract::{ConnectInfo, DefaultBodyLimit, Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use futures_core::Stream;
use serde::Deserialize;
use std::{
    collections::HashMap,
    io::SeekFrom,
    net::SocketAddr,
    path::PathBuf,
    pin::Pin,
    task::{Context, Poll},
    time::Instant,
};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
};
use tokio_util::io::ReaderStream;

#[derive(Deserialize)]
pub struct PinQuery {
    pin: Option<String>,
}

fn auth_ok(state: &AppState, q: &PinQuery, headers: &HeaderMap) -> bool {
    let inner = state.inner.lock().unwrap();
    if !inner.settings.pin_enabled {
        return true;
    }
    let supplied = q
        .pin
        .clone()
        .or_else(|| {
            headers
                .get("x-kanekt-pin")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string())
        })
        .unwrap_or_default();
    supplied == inner.pin
}

pub(crate) fn dedup_path(dir: &std::path::Path, name: &str) -> PathBuf {
    let mut candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let p = std::path::Path::new(name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
    let mut i = 1;
    loop {
        let n = if ext.is_empty() {
            format!("{} ({} )", stem, i).replace(" )", ")")
        } else {
            format!("{} ({}).{}", stem, i, ext)
        };
        candidate = dir.join(n);
        if !candidate.exists() {
            return candidate;
        }
        i += 1;
    }
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status":"ok","name":"Kanekt","version":"1.0.13","device_name":device_name()}))
}

/// Readable name for a device at `ip` with this User-Agent: a discovered
/// Kanekt peer's name if known, else derived from the UA (v1.0.5).
/// Shared by connected-device tracking and pending-upload sender names.
fn device_name_for(state: &AppState, ip: &str, ua: &str) -> String {
    let inner = state.inner.lock().unwrap();
    if let Some(p) = inner.peers.iter().find(|p| p.ip == ip) {
        p.name.clone()
    } else if ua.contains("Android") {
        "Android device".into()
    } else if ua.contains("iPhone") {
        "iPhone".into()
    } else if ua.contains("Windows") {
        "Windows PC".into()
    } else if ua.contains("Macintosh") {
        "Mac".into()
    } else if ua.contains("Linux") {
        "Linux PC".into()
    } else if ua.contains("Mobile") {
        "Mobile device".into()
    } else {
        "Browser".into()
    }
}

/// Peer IP + readable name for an incoming request (v1.0.6). Without
/// ConnectInfo (unit tests) the IP is "unknown" and the name is "Browser".
fn sender_of(
    state: &AppState,
    connect: &Option<ConnectInfo<SocketAddr>>,
    headers: &HeaderMap,
) -> (String, String) {
    let ip = connect
        .as_ref()
        .map(|ConnectInfo(addr)| addr.ip().to_string())
        .unwrap_or_else(|| "unknown".into());
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    (ip.clone(), device_name_for(state, &ip, ua))
}

/// Record a device that just made an authenticated request (v1.0.5).
/// `connect` is Option<> so unit tests (which run the router without
/// ConnectInfo) keep working — they simply skip recording.
fn record_connected(
    state: &AppState,
    connect: &Option<ConnectInfo<SocketAddr>>,
    headers: &HeaderMap,
) {
    let Some(ConnectInfo(addr)) = connect else {
        return;
    };
    let ip = addr.ip().to_string();
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let name = device_name_for(state, &ip, &ua);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    state.connected.lock().unwrap().insert(
        ip.clone(),
        ConnectedDevice {
            ip,
            name,
            last_seen: now,
        },
    );
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Stream wrapper that reports live download progress (v1.0.5): every
/// chunk updates the transfer's transferred count and speed_bps, and
/// when the stream ends the transfer is marked done.
///
/// BUG FIX (v1.0.6): hyper/axum stops polling the body stream once
/// Content-Length bytes are sent, so `poll_next -> None` is never
/// observed for a complete download and the transfer stayed
/// "downloading" at 100% forever. The stream therefore knows its
/// expected end offset (`start_offset + len`) and marks the transfer
/// done IMMEDIATELY when that many bytes have been sent — the None
/// branch is only a second path.
struct ProgressStream<S> {
    inner: S,
    state: AppState,
    transfer_id: String,
    start: Instant,
    start_offset: u64,
    /// Absolute offset (start_offset + len) at which the download is
    /// complete; reaching it marks the transfer done without waiting
    /// for the stream to end.
    expected_end: u64,
    sent: u64,
    done: bool,
}

impl<S, B> Stream for ProgressStream<S>
where
    S: Stream<Item = Result<B, std::io::Error>> + Unpin,
    B: AsRef<[u8]>,
{
    type Item = Result<B, std::io::Error>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match Pin::new(&mut self.inner).poll_next(cx) {
            Poll::Ready(Some(Ok(chunk))) => {
                self.sent += chunk.as_ref().len() as u64;
                let elapsed = self.start.elapsed().as_secs_f64();
                let speed = if elapsed > 0.0 {
                    (self.sent as f64 / elapsed) as u64
                } else {
                    0
                };
                let transferred = self.start_offset + self.sent;
                let complete = transferred >= self.expected_end;
                // Update the transfer inside a scope so the lock guard is
                // dropped before `self.done` is touched (borrow checker).
                let mark_done = {
                    let mut done = false;
                    if let Some(t) = self
                        .state
                        .transfers
                        .lock()
                        .unwrap()
                        .get_mut(&self.transfer_id)
                    {
                        t.transferred = transferred;
                        t.speed_bps = speed;
                        if complete && !self.done {
                            done = true;
                            t.status = "done".into();
                            if t.finished_at == 0 {
                                t.finished_at = now_secs();
                            }
                        }
                    }
                    done
                };
                if mark_done {
                    self.done = true;
                }
                Poll::Ready(Some(Ok(chunk)))
            }
            Poll::Ready(None) => {
                if !self.done {
                    self.done = true;
                    if let Some(t) = self
                        .state
                        .transfers
                        .lock()
                        .unwrap()
                        .get_mut(&self.transfer_id)
                    {
                        t.status = "done".into();
                        t.transferred = self.start_offset + self.sent;
                        if t.finished_at == 0 {
                            t.finished_at = now_secs();
                        }
                    }
                }
                Poll::Ready(None)
            }
            other => other,
        }
    }
}

async fn list_files(
    State(state): State<AppState>,
    connect: Option<ConnectInfo<SocketAddr>>,
    Query(q): Query<PinQuery>,
    headers: HeaderMap,
) -> Response {
    if !auth_ok(&state, &q, &headers) {
        return (StatusCode::UNAUTHORIZED, "Wrong PIN").into_response();
    }
    record_connected(&state, &connect, &headers);
    let files: Vec<SharedFile> = state.inner.lock().unwrap().shared.clone();
    let out: Vec<serde_json::Value> = files
        .iter()
        .map(|f| serde_json::json!({"id": f.id, "name": f.name, "size": f.size}))
        .collect();
    Json(out).into_response()
}

async fn download(
    State(state): State<AppState>,
    connect: Option<ConnectInfo<SocketAddr>>,
    Path(id): Path<String>,
    Query(q): Query<PinQuery>,
    headers: HeaderMap,
) -> Response {
    if !auth_ok(&state, &q, &headers) {
        return (StatusCode::UNAUTHORIZED, "Wrong PIN").into_response();
    }
    record_connected(&state, &connect, &headers);
    let file = {
        let inner = state.inner.lock().unwrap();
        inner.shared.iter().find(|f| f.id == id).cloned()
    };
    let Some(file) = file else {
        return (StatusCode::NOT_FOUND, "File not found").into_response();
    };
    let path = file
        .zip_path
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(&file.path));
    let Ok(mut f) = File::open(&path).await else {
        return (StatusCode::NOT_FOUND, "File missing on disk").into_response();
    };
    let Ok(meta) = f.metadata().await else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Cannot stat file").into_response();
    };
    let total = meta.len();
    // Range support — this is what makes browser downloads resumable.
    let range = headers
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("bytes="))
        .and_then(|v| {
            let (a, b) = v.split_once('-')?;
            let start: u64 = a.parse().ok()?;
            let end: u64 = if b.is_empty() {
                total - 1
            } else {
                b.parse().ok()?
            };
            Some((start, end.min(total.saturating_sub(1))))
        });
    let (start, end, status) = match range {
        Some((s, e)) if s < total && s <= e => (s, e, StatusCode::PARTIAL_CONTENT),
        _ => (0, total.saturating_sub(1), StatusCode::OK),
    };
    let len = end - start + 1;
    if f.seek(SeekFrom::Start(start)).await.is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Seek failed").into_response();
    }
    let limited = f.take(len);
    let transfer_id = uuid::Uuid::new_v4().to_string();
    {
        let mut t = state.transfers.lock().unwrap();
        t.insert(
            transfer_id.clone(),
            TransferInfo {
                id: transfer_id.clone(),
                name: file.name.clone(),
                size: total,
                transferred: start,
                status: "downloading".into(),
                direction: "download".into(),
                speed_bps: 0,
                finished_at: 0,
                size_estimate: false,
            },
        );
    }
    // Live progress: the stream wrapper updates transferred + speed_bps
    // per chunk and marks the transfer done when it ends (v1.0.5).
    let stream = ProgressStream {
        inner: ReaderStream::new(limited),
        state: state.clone(),
        transfer_id: transfer_id.clone(),
        start: Instant::now(),
        start_offset: start,
        expected_end: end + 1,
        sent: 0,
        done: false,
    };
    let body = Body::from_stream(stream);
    let mut resp = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", file.name.replace('"', "")),
        )
        .header(header::CONTENT_LENGTH, len)
        .header(header::ACCEPT_RANGES, "bytes");
    if status == StatusCode::PARTIAL_CONTENT {
        resp = resp.header(
            header::CONTENT_RANGE,
            format!("bytes {}-{}/{}", start, end, total),
        );
    }
    let resp = resp.body(body).unwrap();
    resp
}

/// Download ALL shared files as one ZIP (v1.0.10): the phone page shows
/// a "Download all (N)" button when more than one file is shared.
/// The ZIP is built into a temp file in the cache dir (never held in
/// memory — shared files can be hundreds of MB), streamed to the
/// client, and deleted by a delayed cleanup task. Files missing on
/// disk are skipped rather than failing the whole archive. Stored
/// (uncompressed) entries: shared videos are already compressed, so
/// deflate would only burn CPU.
async fn download_all(
    State(state): State<AppState>,
    connect: Option<ConnectInfo<SocketAddr>>,
    Query(q): Query<PinQuery>,
    headers: HeaderMap,
) -> Response {
    if !auth_ok(&state, &q, &headers) {
        return (StatusCode::UNAUTHORIZED, "Wrong PIN").into_response();
    }
    record_connected(&state, &connect, &headers);
    let shared = state.inner.lock().unwrap().shared.clone();
    if shared.is_empty() {
        return (StatusCode::NOT_FOUND, "No files shared").into_response();
    }
    let mut entries: Vec<(String, PathBuf)> = Vec::new();
    for f in &shared {
        let p = f
            .zip_path
            .clone()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(&f.path));
        if p.exists() {
            entries.push((f.name.clone(), p));
        }
    }
    if entries.is_empty() {
        return (StatusCode::NOT_FOUND, "Shared files missing on disk").into_response();
    }
    // Archive member names must be unique: a second file with the same
    // name gets "name (1).ext" etc.
    let mut seen: Vec<String> = Vec::new();
    let mut named: Vec<(String, PathBuf)> = Vec::new();
    for (name, path) in entries {
        let mut candidate = name.clone();
        let mut i = 1;
        while seen.iter().any(|n| n == &candidate) {
            let p = std::path::Path::new(&name);
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
            candidate = if ext.is_empty() {
                format!("{} ({})", stem, i)
            } else {
                format!("{} ({}).{}", stem, i, ext)
            };
            i += 1;
        }
        seen.push(candidate.clone());
        named.push((candidate, path));
    }
    let cache_dir = {
        let inner = state.inner.lock().unwrap();
        inner.data_dir.join("cache")
    };
    let _ = tokio::fs::create_dir_all(&cache_dir).await;
    let zip_path = cache_dir.join(format!("kanekt-all-{}.zip", uuid::Uuid::new_v4()));
    let build_path = zip_path.clone();
    let built = tokio::task::spawn_blocking(move || -> std::io::Result<u64> {
        let file = std::fs::File::create(&build_path)?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, path) in &named {
            zip.start_file(name.as_str(), options)?;
            let mut f = std::fs::File::open(path)?;
            std::io::copy(&mut f, &mut zip)?;
        }
        zip.finish()?;
        Ok(std::fs::metadata(&build_path).map(|m| m.len()).unwrap_or(0))
    })
    .await;
    let Ok(Ok(len)) = built else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Could not build ZIP").into_response();
    };
    let Ok(f) = File::open(&zip_path).await else {
        return (StatusCode::NOT_FOUND, "ZIP missing").into_response();
    };
    // Delayed cleanup: the client has 5 minutes to finish the download;
    // the temp file is deleted afterwards either way.
    let cleanup_path = zip_path.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(300)).await;
        let _ = tokio::fs::remove_file(cleanup_path).await;
    });
    let body = Body::from_stream(ReaderStream::new(f));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/zip")
        .header(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"Kanekt-files.zip\"",
        )
        .header(header::CONTENT_LENGTH, len)
        .body(body)
        .unwrap()
}

async fn upload(
    State(state): State<AppState>,
    connect: Option<ConnectInfo<SocketAddr>>,
    Query(q): Query<PinQuery>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if !auth_ok(&state, &q, &headers) {
        return (StatusCode::UNAUTHORIZED, "Wrong PIN").into_response();
    }
    record_connected(&state, &connect, &headers);
    let (download_dir, approval_required) = {
        let inner = state.inner.lock().unwrap();
        (inner.download_dir.clone(), inner.settings.approval_required)
    };
    let _ = tokio::fs::create_dir_all(&download_dir).await;
    // Per-file size for the progress bar (v1.0.6): the receiver page sends
    // one request per file with X-Kanekt-File-Size. Fallback: the request
    // Content-Length minus multipart overhead — an estimate, flagged so
    // the UI clamps the shown percent to 99% until the field ends.
    let (header_size, size_estimate) = match headers
        .get("x-kanekt-file-size")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
    {
        Some(s) => (s, false),
        None => (
            headers
                .get(header::CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .map(|c| c.saturating_sub(256))
                .unwrap_or(0),
            true,
        ),
    };
    let (_sender_ip, sender_name) = sender_of(&state, &connect, &headers);
    // Request id (v1.0.11, metadata-first): after the PC user approves
    // a send request, the phone sends this id with every file upload.
    // When approval is on, an upload without an approved request id is
    // refused with a 403 before any byte is written.
    let request_id = headers
        .get("x-kanekt-request-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());
    let mut saved: Vec<String> = Vec::new();
    while let Ok(Some(mut field)) = multipart.next_field().await {
        let Some(name) = field.file_name().map(|s| s.to_string()) else {
            continue;
        };
        // Reject path traversal in uploaded filenames.
        let safe_name = std::path::Path::new(&name)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "upload.bin".into());
        let transfer_id = uuid::Uuid::new_v4().to_string();
        // v1.0.11, metadata-first: when approval is on, the file may
        // only arrive under an already-approved send request — checked
        // BEFORE any byte is written or any file is created. Anything
        // else gets a 403 and nothing is saved anywhere.
        if approval_required {
            let Some(req_id) = request_id.as_deref() else {
                return (
                    StatusCode::FORBIDDEN,
                    "Upload needs an approved send request",
                )
                    .into_response();
            };
            if !state.is_file_approved(req_id, &safe_name) {
                return (
                    StatusCode::FORBIDDEN,
                    "Upload not approved for this file",
                )
                    .into_response();
            }
        }
        // Both paths stream DIRECTLY to the download folder (v1.0.11):
        // with approval on, the request was approved before the phone
        // sent any bytes, so no temp file exists anywhere in the flow.
        let dest = dedup_path(&download_dir, &safe_name);
        let Ok(mut out) = File::create(&dest).await else {
            continue;
        };
        {
            let mut t = state.transfers.lock().unwrap();
            t.insert(
                transfer_id.clone(),
                TransferInfo {
                    id: transfer_id.clone(),
                    name: safe_name.clone(),
                    size: header_size,
                    transferred: 0,
                    status: if approval_required {
                        "uploading".into()
                    } else {
                        "uploading".into()
                    },
                    direction: "upload".into(),
                    speed_bps: 0,
                    finished_at: 0,
                    size_estimate,
                },
            );
        }
        let mut written: u64 = 0;
        let start = Instant::now();
        let mut cancelled = false;
        // A chunk error (e.g. the client disconnecting) must fail the
        // upload, not silently save a partial file as "done" (v1.0.5).
        let mut chunk_error = false;
        loop {
            match field.chunk().await {
                Ok(Some(chunk)) => {
                    if state.cancelled.lock().unwrap().contains(&transfer_id) {
                        cancelled = true;
                        break;
                    }
                    if out.write_all(&chunk).await.is_err() {
                        chunk_error = true;
                        break;
                    }
                    written += chunk.len() as u64;
                    // Live speed (v1.0.5): bytes written / elapsed seconds.
                    let elapsed = start.elapsed().as_secs_f64();
                    let speed = if elapsed > 0.0 {
                        (written as f64 / elapsed) as u64
                    } else {
                        0
                    };
                    if let Some(t) = state.transfers.lock().unwrap().get_mut(&transfer_id) {
                        t.transferred = written;
                        t.speed_bps = speed;
                    }
                }
                Ok(None) => break,
                Err(_) => {
                    chunk_error = true;
                    break;
                }
            }
        }
        let _ = out.flush().await;
        drop(out);
        if cancelled || chunk_error {
            {
                let mut t = state.transfers.lock().unwrap();
                if let Some(t) = t.get_mut(&transfer_id) {
                    t.status = if cancelled { "cancelled" } else { "failed" }.into();
                    t.transferred = written;
                    t.finished_at = now_secs();
                }
            }
            let _ = tokio::fs::remove_file(&dest).await;
            continue;
        }
        // The file is complete and was already validated against the
        // approved request (or approval is off), so it is saved now.
        // Mark the file "received" in its request so the same name
        // cannot be uploaded twice under one approval.
        if approval_required {
            if let Some(req_id) = request_id.as_deref() {
                state.consume_approved_file(req_id, &safe_name);
            }
        }
        {
            let mut t = state.transfers.lock().unwrap();
            if let Some(t) = t.get_mut(&transfer_id) {
                t.status = "done".into();
                t.transferred = written;
                t.size = written;
                t.size_estimate = false;
                t.finished_at = now_secs();
            }
        }
        state.record_history(HistoryEntry {
            id: uuid::Uuid::new_v4().to_string(),
            name: safe_name.clone(),
            size: written,
            direction: "received".into(),
            peer: sender_name.clone(),
            time: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
            status: "done".into(),
        });
        saved.push(safe_name);
    }
    if saved.is_empty() {
        (StatusCode::BAD_REQUEST, "No file received").into_response()
    } else {
        Json(serde_json::json!({"saved": saved})).into_response()
    }
}

#[derive(Deserialize)]
struct UploadStatusQuery {
    id: Option<String>,
}

/// Phone polling endpoint for the approval flow (v1.0.6): after an
/// upload the receiver page polls this every 2s until the PC user
/// approves ("approved") or rejects ("rejected") the file.
async fn upload_status(
    State(state): State<AppState>,
    Query(q): Query<UploadStatusQuery>,
) -> Json<serde_json::Value> {
    let Some(id) = q.id else {
        return Json(serde_json::json!({"status": "unknown"}));
    };
    let status = state
        .transfers
        .lock()
        .unwrap()
        .get(&id)
        .map(|t| t.status.clone())
        .unwrap_or_else(|| "unknown".into());
    let out = match status.as_str() {
        "done" => "approved",
        "rejected" => "rejected",
        _ => "unknown",
    };
    Json(serde_json::json!({"status": out}))
}

#[derive(Deserialize)]
struct SendRequestBody {
    files: Vec<SendRequestFile>,
    #[serde(default)]
    batch_id: Option<String>,
}

#[derive(Deserialize)]
struct SendRequestFile {
    name: String,
    size: u64,
}

#[derive(Deserialize)]
struct SendRequestQuery {
    id: Option<String>,
}

/// Metadata-first send request (v1.0.11): the phone sends file names +
/// sizes FIRST and waits for approval. No bytes are sent or stored
/// here — the popup on the PC shows only names + sizes.
async fn send_request(
    State(state): State<AppState>,
    connect: Option<ConnectInfo<SocketAddr>>,
    Query(q): Query<PinQuery>,
    headers: HeaderMap,
    Json(body): Json<SendRequestBody>,
) -> Response {
    if !auth_ok(&state, &q, &headers) {
        return (StatusCode::UNAUTHORIZED, "Wrong PIN").into_response();
    }
    record_connected(&state, &connect, &headers);
    let (sender_ip, sender_name) = sender_of(&state, &connect, &headers);
    let files: Vec<(String, u64)> = body
        .files
        .into_iter()
        .filter(|f| !f.name.trim().is_empty())
        .map(|f| {
            // Reject path traversal in requested filenames.
            let safe = std::path::Path::new(&f.name)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "upload.bin".into());
            (safe, f.size)
        })
        .collect();
    if files.is_empty() {
        return (StatusCode::BAD_REQUEST, "No files in request").into_response();
    }
    let batch_id = body
        .batch_id
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let id = state.add_send_request(batch_id, sender_name, sender_ip, files);
    Json(serde_json::json!({"request_id": id, "status": "pending"})).into_response()
}

/// Phone polling endpoint for the send-request flow (v1.0.11): the
/// phone waits here until the PC user approves or rejects.
async fn send_request_status(
    State(state): State<AppState>,
    Query(q): Query<SendRequestQuery>,
) -> Json<serde_json::Value> {
    let Some(id) = q.id else {
        return Json(serde_json::json!({"status": "unknown"}));
    };
    let Some(req) = state.get_send_request(&id) else {
        return Json(serde_json::json!({"status": "unknown"}));
    };
    let files: Vec<serde_json::Value> = req
        .files
        .iter()
        .map(|f| serde_json::json!({"name": f.name, "size": f.size, "status": f.status}))
        .collect();
    Json(serde_json::json!({"status": req.status, "files": files}))
}

/// Phone-side cancel of a pending send request (v1.0.11).
async fn send_request_cancel(
    State(state): State<AppState>,
    Query(q): Query<SendRequestQuery>,
) -> Json<serde_json::Value> {
    let Some(id) = q.id else {
        return Json(serde_json::json!({"status": "unknown"}));
    };
    match state.cancel_send_request(&id) {
        Ok(status) => Json(serde_json::json!({"status": status})),
        Err(_) => Json(serde_json::json!({"status": "unknown"})),
    }
}

async fn transfers(State(state): State<AppState>) -> Json<Vec<TransferInfo>> {
    // list_transfers() auto-corrects a download that reached 100% but
    // still says "downloading" and prunes entries finished >120s ago.
    Json(state.list_transfers())
}

/// The app icon, served so the browser receiver page can show it as an
/// <img> instead of a letter placeholder (v1.0.4, Issue 2a).
async fn icon() -> Response {
    let bytes: &[u8] = include_bytes!("../icons/icon.png");
    Response::builder()
        .header(header::CONTENT_TYPE, "image/png")
        .header(header::CONTENT_LENGTH, bytes.len())
        .body(Body::from(bytes.to_vec()))
        .unwrap()
}

/// Bundled Inter font files (v1.0.8): the receiver page uses Inter as a
/// fixed font instead of the phone's system font, so it looks the same
/// on every device. Only the four known files are served; anything else
/// is a 404. The files are OFL-licensed (see assets/fonts/LICENSE.txt).
async fn font(Path(name): Path<String>) -> Response {
    let bytes: Option<&[u8]> = match name.as_str() {
        "Inter-Regular.woff2" => Some(include_bytes!("../assets/fonts/Inter-Regular.woff2")),
        "Inter-Medium.woff2" => Some(include_bytes!("../assets/fonts/Inter-Medium.woff2")),
        "Inter-SemiBold.woff2" => Some(include_bytes!("../assets/fonts/Inter-SemiBold.woff2")),
        "Inter-Bold.woff2" => Some(include_bytes!("../assets/fonts/Inter-Bold.woff2")),
        _ => None,
    };
    let Some(bytes) = bytes else {
        return (StatusCode::NOT_FOUND, "Font not found").into_response();
    };
    Response::builder()
        .header(header::CONTENT_TYPE, "font/woff2")
        .header(header::CONTENT_LENGTH, bytes.len())
        .header(header::CACHE_CONTROL, "public, max-age=31536000")
        .body(Body::from(bytes.to_vec()))
        .unwrap()
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { Html(crate::RECEIVER_HTML) }))
        .route("/icon.png", get(icon))
        .route("/fonts/:name", get(font))
        .route("/api/health", get(health))
        .route("/api/files", get(list_files))
        .route("/api/transfers", get(transfers))
        .route("/api/upload-status", get(upload_status))
        .route("/api/send-request", post(send_request))
        .route("/api/send-request-status", get(send_request_status))
        .route("/api/send-request-cancel", post(send_request_cancel))
        .route("/download/:id", get(download))
        .route("/api/download-all", get(download_all))
        .route("/upload", post(upload))
        // axum caps request bodies at 2 MB by default — that silently
        // truncated phone uploads above ~2 MB (v1.0.5 live test). Local
        // WiFi transfers must not be capped.
        .layer(DefaultBodyLimit::disable())
        .with_state(state)
}

pub async fn serve(state: AppState, port: u16) {
    let listener = match tokio::net::TcpListener::bind(("0.0.0.0", port)).await {
        Ok(l) => {
            // v1.0.12: a successful bind clears any earlier busy-port
            // error (e.g. after the user pressed Retry).
            *state.server_error.lock().unwrap() = None;
            l
        }
        Err(e) => {
            eprintln!("Kanekt server failed to bind port {}: {}", port, e);
            // v1.0.12, strict port: NEVER fall back to another port.
            // Record the failure so the UI shows it instead of the
            // QR/link — the app serves nowhere until the user frees
            // the port or picks a Custom one.
            *state.server_error.lock().unwrap() = Some(format!(
                "Port {} is busy — another app (or Kanekt) is already using it. Free port {} or switch to Custom port in Settings.",
                port, port
            ));
            return;
        }
    };
    println!("Kanekt server listening on 0.0.0.0:{}", port);
    // into_make_service_with_connect_info so handlers can see the peer
    // IP (v1.0.5 connected-device tracking).
    if let Err(e) = axum::serve(
        listener,
        router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    {
        eprintln!("Kanekt server error: {}", e);
    }
}

#[allow(dead_code)]
pub fn _unused(_m: &HashMap<String, String>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Inner, Settings};
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    fn test_state(shared: Vec<SharedFile>) -> AppState {
        // Unique dir per test (v1.0.11): tests run in parallel and share
        // nothing — an earlier run's leftover temp file must never make
        // a later test's "nothing preloaded" assertion fail.
        let dir =
            std::env::temp_dir().join(format!("kanekt-test-data-{}", uuid::Uuid::new_v4()));
        let _ = std::fs::create_dir_all(&dir);
        AppState {
            inner: Arc::new(Mutex::new(Inner {
                lan_ip: "127.0.0.1".into(),
                port: 8080,
                pin: "123456".into(),
                settings: Settings::default(),
                download_dir: dir.clone(),
                shared,
                history: Vec::new(),
                peers: Vec::new(),
                data_dir: dir,
            })),
            transfers: Arc::new(Mutex::new(HashMap::new())),
            cancelled: Arc::new(Mutex::new(std::collections::HashSet::new())),
            connected: Arc::new(Mutex::new(HashMap::new())),
            pending_requests: Arc::new(Mutex::new(Vec::new())),
            server_error: Arc::new(Mutex::new(None)),
            server_starting: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    #[tokio::test]
    async fn health_reports_device_name_and_version() {
        // v1.0.5: /api/health must include device_name for the receiver
        // page's "Connected to <name>" line.
        let state = test_state(vec![]);
        let app = router(state);
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["version"], "1.0.13");
        assert!(
            v["device_name"].as_str().map(|s| !s.is_empty()).unwrap_or(false),
            "device_name missing/empty: {}",
            v
        );
    }

    #[tokio::test]
    async fn root_serves_html_content_type() {
        // Regression test for the v1.0 bug: "/" returned the receiver page
        // as text/plain, so phone browsers showed raw HTML source.
        let state = test_state(vec![]);
        let app = router(state);
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let ct = res
            .headers()
            .get(header::CONTENT_TYPE)
            .expect("Content-Type header")
            .to_str()
            .unwrap()
            .to_string();
        assert!(ct.contains("text/html"), "Content-Type was: {}", ct);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&body);
        assert!(
            text.starts_with("<!doctype html>"),
            "body did not start with doctype: {:.80}",
            text
        );
    }

    #[tokio::test]
    async fn icon_png_served_and_receiver_uses_it() {
        // v1.0.5, Issue 2: the receiver page must show the real icon as
        // an <img>, never a "K" letter span, and /icon.png must serve PNG.
        let state = test_state(vec![]);
        let app = router(state);
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/icon.png")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get(header::CONTENT_TYPE).unwrap(),
            "image/png"
        );
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(body.starts_with(&[0x89, b'P', b'N', b'G']), "not a PNG");
        assert!(body.len() > 1000, "icon body suspiciously small");

        let res = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains(r#"src="/icon.png""#), "no icon img in page");
        assert!(!text.contains(r#"<span class="logo">K</span>"#), "K logo span still present");
        assert!(text.contains(".drop{display:flex"), "drop box not flex");
        assert!(text.contains("Kanekt 1.0.13 - © MD ANIK BISWAS"), "footer not updated");
        // v1.0.8: Inter @font-face present, and the header "Connected"
        // span is gone — the device card pill is the only indicator.
        assert!(text.contains("@font-face"), "Inter @font-face missing");
        assert!(text.contains("font-family:'Inter'"), "Inter font-family missing");
        assert!(!text.contains("id=\"conn\""), "header Connected span still present");
        assert!(text.contains("id=\"devCard\""), "device card missing");
    }

    #[tokio::test]
    async fn fonts_served_as_woff2() {
        // v1.0.8: the four bundled Inter weights are served as
        // font/woff2; unknown font names are a 404.
        let state = test_state(vec![]);
        let app = router(state);
        for name in [
            "Inter-Regular.woff2",
            "Inter-Medium.woff2",
            "Inter-SemiBold.woff2",
            "Inter-Bold.woff2",
        ] {
            let res = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(format!("/fonts/{}", name))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK, "font {} not OK", name);
            assert_eq!(
                res.headers().get(header::CONTENT_TYPE).unwrap(),
                "font/woff2",
                "font {} wrong content type",
                name
            );
            let body = res.into_body().collect().await.unwrap().to_bytes();
            assert!(body.starts_with(b"wOF2"), "font {} is not woff2", name);
            assert!(body.len() > 50_000, "font {} suspiciously small", name);
        }
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/fonts/ComicSans.woff2")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn download_updates_transfer_progress_live() {
        // v1.0.5: downloading must update the transfer entry as bytes
        // stream out (transferred, speed_bps) and mark it done at the end.
        let path = std::env::temp_dir().join("kanekt-test-progress.bin");
        let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&path, &data).unwrap();
        let state = test_state(vec![SharedFile {
            id: "prog".into(),
            name: "progress.bin".into(),
            path: path.to_string_lossy().to_string(),
            size: 200_000,
            is_dir: false,
            zip_path: None,
        }]);
        let app = router(state.clone());
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/download/prog?pin=123456")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body.len(), 200_000);
        let transfers = state.transfers.lock().unwrap();
        assert_eq!(transfers.len(), 1, "expected one transfer entry");
        let t = transfers.values().next().unwrap();
        assert_eq!(t.transferred, 200_000, "transferred not fully updated");
        // v1.0.6, Bug 1: the status itself must be "done" — in v1.0.5 the
        // entry reached 200_000/200_000 (100%) yet still said
        // "downloading" on a real client because hyper never polled the
        // stream to None. The ProgressStream now marks done at the
        // expected end offset, and list_transfers() corrects it too.
        assert_eq!(t.status, "done", "transfer stuck at downloading after 100%");
        assert!(t.speed_bps > 0, "speed_bps was never set: {}", t.speed_bps);
        drop(transfers);
        let listed = state.list_transfers();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].status, "done", "list_transfers did not report done");
    }

    /// Build a one-file multipart body for upload tests.
    fn multipart_body(boundary: &str, filename: &str, data: &[u8]) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
        b.extend_from_slice(
            format!(
                "Content-Disposition: form-data; name=\"file\"; filename=\"{}\"\r\nContent-Type: application/octet-stream\r\n\r\n",
                filename
            )
            .as_bytes(),
        );
        b.extend_from_slice(data);
        b.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());
        b
    }

    #[tokio::test]
    async fn upload_size_header_sets_transfer_size() {
        // v1.0.6, Bug 2: an upload with X-Kanekt-File-Size must set the
        // transfer's size so the bar can show %. Approval is off here
        // so the upload completes without a send request.
        let state = test_state(vec![]);
        {
            let mut inner = state.inner.lock().unwrap();
            inner.settings.approval_required = false;
        }
        let app = router(state.clone());
        let data = vec![b'x'; 5000];
        let body = multipart_body("BOUNDARY42", "hello.txt", &data);
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/upload?pin=123456")
                    .method("POST")
                    .header(header::CONTENT_TYPE, "multipart/form-data; boundary=BOUNDARY42")
                    .header("x-kanekt-file-size", "5000")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let transfers = state.list_transfers();
        assert_eq!(transfers.len(), 1);
        assert_eq!(transfers[0].size, 5000, "transfer size not taken from header");
        assert_eq!(transfers[0].status, "done");
        let download_dir = state.inner.lock().unwrap().download_dir.clone();
        let saved = download_dir.join("hello.txt");
        assert!(saved.exists(), "direct-save file missing");
        assert_eq!(std::fs::metadata(&saved).unwrap().len(), 5000);
        let _ = std::fs::remove_file(&saved);
    }

    #[tokio::test]
    async fn upload_without_approval_saves_directly() {
        // v1.0.6: with approval_required=false the v1.0.5 behaviour is
        // kept — the file goes straight to the download folder.
        let state = test_state(vec![]);
        {
            let mut inner = state.inner.lock().unwrap();
            inner.settings.approval_required = false;
        }
        let app = router(state.clone());
        let body = multipart_body("BOUNDARY42", "direct.txt", b"hello");
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/upload?pin=123456")
                    .method("POST")
                    .header(header::CONTENT_TYPE, "multipart/form-data; boundary=BOUNDARY42")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let download_dir = state.inner.lock().unwrap().download_dir.clone();
        let saved = download_dir.join("direct.txt");
        assert!(saved.exists(), "direct-save file missing");
        assert!(state.pending_requests.lock().unwrap().is_empty());
        let _ = std::fs::remove_file(&saved);
    }

    #[tokio::test]
    async fn metadata_first_send_request_flow() {
        // v1.0.11: the phone sends metadata first — NO bytes reach the
        // PC before approval. Covers: (a) upload with an approved
        // request id succeeds and lands in Downloads; (b) upload
        // without a request id -> 403, nothing saved; (c) upload with
        // a PENDING request id -> 403, nothing saved; (d) approve a
        // 2-file request after cancelling 1 file, upload both -> only
        // the approved file is accepted; (e) reject a request -> its
        // uploads get 403.
        let state = test_state(vec![]);
        let app = router(state.clone());
        let download_dir = state.inner.lock().unwrap().download_dir.clone();
        let pending_dir = state
            .inner
            .lock()
            .unwrap()
            .data_dir
            .join("cache")
            .join("pending");
        let send_request = |files_json: serde_json::Value| {
            let app = app.clone();
            async move {
                app.oneshot(
                    Request::builder()
                        .uri("/api/send-request?pin=123456")
                        .method("POST")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(files_json.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap()
            }
        };
        let upload = |filename: &str, data: &[u8], req: Option<&str>| {
            let app = app.clone();
            let body = multipart_body("BOUNDARY42", filename, data);
            let mut r = Request::builder()
                .uri("/upload?pin=123456")
                .method("POST")
                .header(header::CONTENT_TYPE, "multipart/form-data; boundary=BOUNDARY42")
                .header("x-kanekt-file-size", data.len().to_string());
            if let Some(id) = req {
                r = r.header("x-kanekt-request-id", id);
            }
            let req = r.body(Body::from(body)).unwrap();
            async move { app.oneshot(req).await.unwrap() }
        };
        let req_status = |id: &str| {
            let app = app.clone();
            let id = id.to_string();
            async move {
                let res = app
                    .oneshot(
                        Request::builder()
                            .uri(format!("/api/send-request-status?id={}", id))
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                serde_json::from_slice::<serde_json::Value>(
                    &res.into_body().collect().await.unwrap().to_bytes(),
                )
                .unwrap()
            }
        };

        // (b) No request id at all -> 403, nothing saved, no transfer.
        let r = upload("nope.txt", b"abc", None).await;
        assert_eq!(
            r.status(),
            StatusCode::FORBIDDEN,
            "upload without request id was not refused"
        );
        assert!(!download_dir.join("nope.txt").exists());
        assert!(state.list_transfers().is_empty());

        // Send a 2-file request: nothing lands anywhere yet — no file
        // in Downloads, no transfer entry, no bytes under cache/pending.
        let r = send_request(serde_json::json!({"files": [{"name": "a.txt", "size": 3}, {"name": "b.txt", "size": 5}], "batch_id": "batch-1"})).await;
        assert_eq!(r.status(), StatusCode::OK);
        let v: serde_json::Value =
            serde_json::from_slice(&r.into_body().collect().await.unwrap().to_bytes()).unwrap();
        assert_eq!(v["status"], "pending");
        let req_id = v["request_id"].as_str().unwrap().to_string();
        assert!(!download_dir.join("a.txt").exists(), "a.txt preloaded");
        assert!(!download_dir.join("b.txt").exists(), "b.txt preloaded");
        assert!(
            state.list_transfers().is_empty(),
            "a transfer exists before approval"
        );
        let preloaded = pending_dir.exists()
            && std::fs::read_dir(&pending_dir)
                .map(|mut d| d.next().is_some())
                .unwrap_or(false);
        assert!(!preloaded, "bytes preloaded under cache/pending");
        assert_eq!(state.pending_batches().len(), 1);
        assert_eq!(state.pending_batches()[0].files.len(), 2);
        assert_eq!(req_status(&req_id).await["status"], "pending");

        // (c) Upload with the PENDING request id -> 403, nothing saved.
        let r = upload("a.txt", b"aaa", Some(&req_id)).await;
        assert_eq!(
            r.status(),
            StatusCode::FORBIDDEN,
            "upload under a pending request was not refused"
        );
        assert!(!download_dir.join("a.txt").exists());

        // (d) Cancel file b while pending, approve the batch, upload both.
        let batch = state
            .pending_batches()
            .into_iter()
            .find(|b| b.batch_id == "batch-1")
            .unwrap();
        let b_file = batch
            .files
            .iter()
            .find(|f| f.name == "b.txt")
            .unwrap()
            .clone();
        assert_eq!(state.cancel_pending_file(&b_file.id).unwrap(), "b.txt");
        let names = state.approve_batch("batch-1").unwrap();
        assert_eq!(names, vec!["a.txt"]);
        let st = req_status(&req_id).await;
        assert_eq!(st["status"], "approved");
        assert_eq!(st["files"][0]["status"], "approved");
        assert_eq!(st["files"][1]["status"], "skipped");

        // (a) The approved file uploads fine and lands in Downloads.
        let r = upload("a.txt", b"aaa", Some(&req_id)).await;
        assert_eq!(r.status(), StatusCode::OK);
        let v: serde_json::Value =
            serde_json::from_slice(&r.into_body().collect().await.unwrap().to_bytes()).unwrap();
        assert_eq!(v["saved"][0], "a.txt");
        assert!(download_dir.join("a.txt").exists());
        let t = state
            .list_transfers()
            .into_iter()
            .find(|t| t.name == "a.txt")
            .unwrap();
        assert_eq!(t.status, "done");

        // The cancelled file is refused even with the approved request id.
        let r = upload("b.txt", b"bbbbb", Some(&req_id)).await;
        assert_eq!(
            r.status(),
            StatusCode::FORBIDDEN,
            "cancelled file was accepted"
        );
        assert!(!download_dir.join("b.txt").exists());

        // (e) Reject a fresh request -> its uploads get 403.
        let r = send_request(serde_json::json!({"files": [{"name": "c.txt", "size": 3}], "batch_id": "batch-2"})).await;
        assert_eq!(r.status(), StatusCode::OK);
        let v: serde_json::Value =
            serde_json::from_slice(&r.into_body().collect().await.unwrap().to_bytes()).unwrap();
        let req2 = v["request_id"].as_str().unwrap().to_string();
        assert_eq!(state.reject_batch("batch-2").unwrap(), vec!["c.txt"]);
        assert_eq!(req_status(&req2).await["status"], "rejected");
        let r = upload("c.txt", b"ccc", Some(&req2)).await;
        assert_eq!(
            r.status(),
            StatusCode::FORBIDDEN,
            "upload under a rejected request was not refused"
        );
        assert!(!download_dir.join("c.txt").exists());
        assert!(state.pending_batches().is_empty());

        // Cleanup.
        let _ = std::fs::remove_file(download_dir.join("a.txt"));
    }


    #[tokio::test]
    async fn download_all_returns_valid_zip() {
        // v1.0.10, Item 5: /api/download-all returns one ZIP containing
        // every shared file that still exists on disk; wrong PIN is a
        // 401 and an empty share list is a 404. (Reconstructed in
        // v1.0.11 after the test-region rewrite dropped the original.)
        let dir = std::env::temp_dir().join(format!("kanekt-test-dlall-{}", uuid::Uuid::new_v4()));
        let _ = std::fs::create_dir_all(&dir);
        let a = dir.join("a.txt");
        let b = dir.join("b.txt");
        std::fs::write(&a, b"alpha").unwrap();
        std::fs::write(&b, b"bravo-bravo").unwrap();
        let missing = dir.join("gone.txt"); // never created
        let state = test_state(vec![
            SharedFile {
                id: "a".into(),
                name: "a.txt".into(),
                path: a.to_string_lossy().to_string(),
                size: 5,
                is_dir: false,
                zip_path: None,
            },
            SharedFile {
                id: "b".into(),
                name: "b.txt".into(),
                path: b.to_string_lossy().to_string(),
                size: 11,
                is_dir: false,
                zip_path: None,
            },
            SharedFile {
                id: "gone".into(),
                name: "gone.txt".into(),
                path: missing.to_string_lossy().to_string(),
                size: 0,
                is_dir: false,
                zip_path: None,
            },
        ]);
        let app = router(state.clone());
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/download-all?pin=123456")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
        let mut names: Vec<String> = Vec::new();
        for i in 0..zip.len() {
            let mut f = zip.by_index(i).unwrap();
            let mut content = Vec::new();
            use std::io::Read;
            f.read_to_end(&mut content).unwrap();
            names.push(f.name().to_string());
            match f.name() {
                "a.txt" => assert_eq!(content, b"alpha"),
                "b.txt" => assert_eq!(content, b"bravo-bravo"),
                other => panic!("unexpected zip entry {}", other),
            }
        }
        names.sort();
        assert_eq!(names, vec!["a.txt", "b.txt"], "missing file was not skipped");

        // Wrong PIN -> 401.
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/download-all?pin=000000")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // Empty share list -> 404.
        let empty_state = test_state(vec![]);
        let app2 = router(empty_state);
        let res = app2
            .oneshot(
                Request::builder()
                    .uri("/api/download-all?pin=123456")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);
    }

    #[tokio::test]
    async fn download_full_and_range_resume() {
        let path = std::env::temp_dir().join("kanekt-test-file.bin");
        let data: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&path, &data).unwrap();
        let state = test_state(vec![SharedFile {
            id: "abc".into(),
            name: "test.bin".into(),
            path: path.to_string_lossy().to_string(),
            size: 1000,
            is_dir: false,
            zip_path: None,
        }]);
        let app = router(state);

        // Full download, correct PIN.
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/download/abc?pin=123456")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body.len(), 1000);
        assert_eq!(&body[..], &data[..]);

        // Range resume: bytes 900-999.
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/download/abc?pin=123456")
                    .header(header::RANGE, "bytes=900-999")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            res.headers().get(header::CONTENT_RANGE).unwrap(),
            "bytes 900-999/1000"
        );
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body.len(), 100);
        assert_eq!(&body[..], &data[900..]);

        // Wrong PIN -> 401, unknown id -> 404.
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/download/abc?pin=000000")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/download/nope?pin=123456")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn pick_port_is_strict_auto_is_always_8080() {
        // v1.0.12: Auto must stay 8080 — the old scan for the next free
        // port silently served on 8081/8082 while Settings said 8080.
        let mut auto = Settings::default();
        auto.port_mode = "auto".into();
        assert_eq!(crate::pick_port(&auto), 8080);
        let mut custom = Settings::default();
        custom.port_mode = "custom".into();
        custom.custom_port = 8099;
        assert_eq!(crate::pick_port(&custom), 8099);
    }

    #[tokio::test]
    async fn serve_on_occupied_port_reports_error_and_serves_nowhere() {
        // v1.0.12: when the chosen port is busy, serve() must record
        // the error and NOT fall back to another port.
        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        // Drop the probe BEFORE occupying the port: it still holds
        // 127.0.0.1:port, so a 0.0.0.0 bind would fail with EADDRINUSE.
        drop(probe);
        let _occupier = std::net::TcpListener::bind(("0.0.0.0", port)).unwrap();
        let state = test_state(vec![]);
        let err_state = state.clone();
        tokio::spawn(async move { serve(state, port).await });
        // Give the spawned task time to attempt the bind and fail.
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let err = err_state.server_error.lock().unwrap().clone();
        assert!(
            err.as_deref()
                .map(|m| m.contains(&port.to_string()) && m.contains("busy"))
                .unwrap_or(false),
            "expected a busy-port error for {}, got {:?}",
            port,
            err
        );
        // Nothing is listening on the next ports either — no fallback.
        for p in [port.wrapping_add(1), port.wrapping_add(2)] {
            assert!(
                std::net::TcpStream::connect(("127.0.0.1", p)).is_err(),
                "something is listening on fallback port {}",
                p
            );
        }
    }
}
