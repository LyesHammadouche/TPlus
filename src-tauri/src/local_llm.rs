// Integrated local LLM: downloads a GGUF model + the llama.cpp server binary
// on first use, then manages the llama-server process on port 18394.
// The server speaks the OpenAI chat-completions format, so the existing
// call_ai command works against it unchanged.

use once_cell::sync::Lazy;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{Emitter, Manager};
use tokio::io::AsyncWriteExt;

const PORT: u16 = 18394;
const HEALTH_URL: &str = "http://127.0.0.1:18394/health";
const LLAMA_RELEASE_API: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases/latest";

struct ModelInfo {
    file: &'static str,
    url: &'static str,
}

fn model_info(id: &str) -> Option<ModelInfo> {
    match id {
        "gemma-3-4b-it-q4km" => Some(ModelInfo {
            file: "gemma-3-4b-it-Q4_K_M.gguf",
            url: "https://huggingface.co/ggml-org/gemma-3-4b-it-GGUF/resolve/main/gemma-3-4b-it-Q4_K_M.gguf",
        }),
        "gemma-3-4b-it-q8" => Some(ModelInfo {
            file: "gemma-3-4b-it-Q8_0.gguf",
            url: "https://huggingface.co/ggml-org/gemma-3-4b-it-GGUF/resolve/main/gemma-3-4b-it-Q8_0.gguf",
        }),
        _ => None,
    }
}

struct LlmState {
    child: Option<Child>,
    status: String, // stopped | downloading | starting | running | error
    progress: f32,
    model: String,
    error: String,
}

static STATE: Lazy<Mutex<LlmState>> = Lazy::new(|| {
    Mutex::new(LlmState {
        child: None,
        status: "stopped".to_string(),
        progress: 0.0,
        model: String::new(),
        error: String::new(),
    })
});

#[derive(Serialize, Clone)]
pub struct LlmStatus {
    status: String,
    progress: f32,
    model: String,
    error: String,
    downloaded: bool,
}

#[derive(Serialize, Clone)]
struct ProgressPayload {
    phase: &'static str, // "model" | "binary"
    downloaded: u64,
    total: u64,
    percent: u32,
}

fn models_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("models"))
}

fn bin_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("bin"))
}

fn server_binary_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let name = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    Ok(bin_dir(app)?.join(name))
}

async fn health_ok() -> bool {
    let client = match reqwest::Client::builder().timeout(Duration::from_secs(2)).build() {
        Ok(c) => c,
        Err(_) => return false,
    };
    matches!(client.get(HEALTH_URL).send().await, Ok(r) if r.status().is_success())
}

// Streaming download to <dest>.part, renamed to <dest> on success.
// Emits "local-llm-progress" events (throttled to whole-percent changes).
async fn download_file(
    app: &tauri::AppHandle,
    url: &str,
    dest: &Path,
    phase: &'static str,
) -> Result<(), String> {
    let part = dest.with_file_name(format!(
        "{}.part",
        dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
    ));

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;

    let mut resp = client
        .get(url)
        .header("User-Agent", "TPlus")
        .send()
        .await
        .map_err(|e| format!("Download request failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Download failed: HTTP {}", resp.status().as_u16()));
    }

    let total = resp.content_length().unwrap_or(0);

    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|e| e.to_string())?;
    }
    let mut file = tokio::fs::File::create(&part).await.map_err(|e| e.to_string())?;

    let mut downloaded: u64 = 0;
    let mut last_percent: u32 = u32::MAX;
    loop {
        match resp.chunk().await {
            Ok(Some(chunk)) => {
                file.write_all(&chunk).await.map_err(|e| e.to_string())?;
                downloaded += chunk.len() as u64;
                let percent = if total > 0 { (downloaded * 100 / total) as u32 } else { 0 };
                if percent != last_percent {
                    last_percent = percent;
                    if let Ok(mut st) = STATE.lock() {
                        st.progress = percent as f32;
                    }
                    let _ = app.emit(
                        "local-llm-progress",
                        ProgressPayload { phase, downloaded, total, percent },
                    );
                }
            }
            Ok(None) => break,
            Err(e) => {
                drop(file);
                let _ = tokio::fs::remove_file(&part).await;
                return Err(format!("Download interrupted: {}", e));
            }
        }
    }

    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);

    if total > 0 && downloaded != total {
        let _ = tokio::fs::remove_file(&part).await;
        return Err("Download incomplete (size mismatch) — please retry".to_string());
    }

    tokio::fs::rename(&part, dest).await.map_err(|e| e.to_string())?;
    Ok(())
}

// Files worth keeping from the release archive: the server binary and the
// shared libraries it needs at runtime.
fn keep_archive_file(fname: &str) -> bool {
    fname.starts_with("llama-server")
        || fname.ends_with(".dll")
        || fname.ends_with(".dylib")
        || fname.ends_with(".metal")
        || fname.contains(".so")
}

// Flatten the llama.cpp release archive into bin_dir.
// Windows releases ship as .zip, Linux/macOS ones as .tar.gz.
fn extract_llama_archive(archive_path: &Path, dest: &Path) -> Result<(), String> {
    let name = archive_path.to_string_lossy().to_string();
    let file = std::fs::File::open(archive_path).map_err(|e| e.to_string())?;

    if name.ends_with(".tar.gz") {
        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(file));
        for entry in archive.entries().map_err(|e| format!("Bad archive: {}", e))? {
            let mut entry = entry.map_err(|e| e.to_string())?;
            if !entry.header().entry_type().is_file() {
                continue;
            }
            let fname = match entry.path().ok().and_then(|p| {
                p.file_name().map(|n| n.to_string_lossy().to_string())
            }) {
                Some(n) => n,
                None => continue,
            };
            if !keep_archive_file(&fname) {
                continue;
            }
            let out_path = dest.join(&fname);
            let mut out = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        }
        return Ok(());
    }

    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Bad archive: {}", e))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let fname = match Path::new(entry.name()).file_name() {
            Some(n) => n.to_string_lossy().to_string(),
            None => continue,
        };
        if !keep_archive_file(&fname) {
            continue;
        }
        let out_path = dest.join(&fname);
        let mut out = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// Download llama-server from the latest official llama.cpp release if missing.
async fn ensure_server_binary(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let bin = server_binary_path(app)?;
    if bin.exists() {
        return Ok(bin);
    }

    log::info!("local_llm: llama-server not found, fetching latest release info");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let release: serde_json::Value = client
        .get(LLAMA_RELEASE_API)
        .header("User-Agent", "TPlus")
        .send()
        .await
        .map_err(|e| format!("Could not reach GitHub: {}", e))?
        .json()
        .await
        .map_err(|e| format!("Bad GitHub response: {}", e))?;

    let assets = release["assets"]
        .as_array()
        .ok_or("No assets found in latest llama.cpp release")?;

    // Asset naming has varied across releases — try patterns in order.
    // Plain CPU builds run everywhere; GPU variants (cuda/vulkan/...) carry
    // extra tokens so these substrings only match the CPU build.
    let patterns: &[&str] = if cfg!(windows) {
        &["bin-win-cpu-x64.zip", "bin-win-avx2-x64.zip"]
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            &["bin-macos-arm64"]
        } else {
            &["bin-macos-x64"]
        }
    } else {
        &["bin-ubuntu-x64", "bin-ubuntu-cpu-x64"]
    };

    let url = patterns
        .iter()
        .find_map(|p| {
            assets.iter().find_map(|a| {
                let name = a["name"].as_str()?;
                if name.contains(p) {
                    a["browser_download_url"].as_str().map(String::from)
                } else {
                    None
                }
            })
        })
        .ok_or("No llama.cpp build matching this platform in the latest release")?;

    let dir = bin_dir(app)?;
    let ext = if url.ends_with(".tar.gz") { "tar.gz" } else { "zip" };
    let archive_path = dir.join(format!("llama-server.{}", ext));
    download_file(app, &url, &archive_path, "binary").await?;

    let ap = archive_path.clone();
    let dd = dir.clone();
    tauri::async_runtime::spawn_blocking(move || extract_llama_archive(&ap, &dd))
        .await
        .map_err(|e| e.to_string())??;
    let _ = tokio::fs::remove_file(&archive_path).await;

    if !bin.exists() {
        return Err("llama-server binary not found in the downloaded archive".to_string());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755));
    }

    Ok(bin)
}

fn kill_child(st: &mut LlmState) {
    if let Some(mut child) = st.child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[tauri::command]
pub async fn download_model(app: tauri::AppHandle, model_id: String) -> Result<(), String> {
    let info = model_info(&model_id).ok_or_else(|| format!("Unknown model: {}", model_id))?;
    let dest = models_dir(&app)?.join(info.file);
    if dest.exists() {
        return Ok(());
    }

    {
        let mut st = STATE.lock().unwrap();
        if st.status == "downloading" {
            return Err("A download is already in progress".to_string());
        }
        st.status = "downloading".to_string();
        st.progress = 0.0;
        st.error.clear();
    }

    log::info!("local_llm: downloading model {} from {}", model_id, info.url);
    let result = download_file(&app, info.url, &dest, "model").await;

    let mut st = STATE.lock().unwrap();
    match result {
        Ok(()) => {
            st.progress = 100.0;
            st.status = if st.child.is_some() { "running" } else { "stopped" }.to_string();
            log::info!("local_llm: model {} downloaded", model_id);
            Ok(())
        }
        Err(e) => {
            st.status = "error".to_string();
            st.error = e.clone();
            log::error!("local_llm: model download failed: {}", e);
            Err(e)
        }
    }
}

#[tauri::command]
pub async fn start_local_llm(app: tauri::AppHandle, model_id: String) -> Result<(), String> {
    let info = model_info(&model_id).ok_or_else(|| format!("Unknown model: {}", model_id))?;

    {
        let mut st = STATE.lock().unwrap();
        if st.status == "downloading" {
            return Err("Busy downloading — try again once it finishes".to_string());
        }
        if let Some(child) = st.child.as_mut() {
            if child.try_wait().ok().flatten().is_none() {
                if st.model == model_id {
                    return Ok(()); // already running with this model
                }
                kill_child(&mut st); // model changed: restart with the new one
            } else {
                st.child = None;
            }
        }
    }

    let model_path = models_dir(&app)?.join(info.file);
    if !model_path.exists() {
        return Err("Model not downloaded yet".to_string());
    }

    // Something already answering on our port (e.g. a server left over from a
    // previous app run)? Adopt it instead of failing to bind.
    if health_ok().await {
        let mut st = STATE.lock().unwrap();
        st.status = "running".to_string();
        st.model = model_id;
        st.error.clear();
        log::info!("local_llm: adopted already-running server on port {}", PORT);
        return Ok(());
    }

    let server = ensure_server_binary(&app).await?;

    {
        let mut st = STATE.lock().unwrap();
        st.status = "starting".to_string();
        st.model = model_id.clone();
        st.error.clear();
    }

    log::info!("local_llm: starting llama-server with {}", model_path.display());
    let mut cmd = Command::new(&server);
    cmd.arg("-m")
        .arg(&model_path)
        .arg("--host")
        .arg("127.0.0.1")
        .arg("--port")
        .arg(PORT.to_string())
        .arg("-c")
        .arg("4096")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let child = cmd.spawn().map_err(|e| format!("Failed to start llama-server: {}", e))?;
    STATE.lock().unwrap().child = Some(child);

    // Wait until the server reports healthy (model loading can take a while).
    for _ in 0..240 {
        // 240 × 500ms = 120s
        if health_ok().await {
            STATE.lock().unwrap().status = "running".to_string();
            log::info!("local_llm: server is up on port {}", PORT);
            return Ok(());
        }
        {
            let mut st = STATE.lock().unwrap();
            let exited = st
                .child
                .as_mut()
                .map_or(true, |c| c.try_wait().ok().flatten().is_some());
            if exited {
                st.child = None;
                st.status = "error".to_string();
                st.error = format!(
                    "llama-server exited unexpectedly — port {} may be in use, or the model file is corrupted (try re-downloading)",
                    PORT
                );
                return Err(st.error.clone());
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    let mut st = STATE.lock().unwrap();
    kill_child(&mut st);
    st.status = "error".to_string();
    st.error = "Timed out waiting for the local model to load".to_string();
    Err(st.error.clone())
}

#[tauri::command]
pub fn stop_local_llm() -> Result<(), String> {
    let mut st = STATE.lock().unwrap();
    kill_child(&mut st);
    if st.status != "downloading" {
        st.status = "stopped".to_string();
        st.error.clear();
    }
    log::info!("local_llm: server stopped");
    Ok(())
}

#[tauri::command]
pub fn check_local_llm(app: tauri::AppHandle, model_id: Option<String>) -> LlmStatus {
    let mut st = STATE.lock().unwrap();

    // Detect a crashed/externally-killed server.
    if st.status == "running" {
        let alive = st
            .child
            .as_mut()
            .map_or(true, |c| c.try_wait().ok().flatten().is_none());
        if !alive {
            st.child = None;
            st.status = "stopped".to_string();
        }
    }

    let query_model = model_id.filter(|m| !m.is_empty()).unwrap_or_else(|| st.model.clone());
    let downloaded = model_info(&query_model)
        .and_then(|info| models_dir(&app).ok().map(|d| d.join(info.file).exists()))
        .unwrap_or(false);

    LlmStatus {
        status: st.status.clone(),
        progress: st.progress,
        model: st.model.clone(),
        error: st.error.clone(),
        downloaded,
    }
}

#[tauri::command]
pub fn get_local_model_path(app: tauri::AppHandle) -> Result<String, String> {
    Ok(models_dir(&app)?.to_string_lossy().to_string())
}

// Kill the llama-server child on app exit so it doesn't outlive TPlus.
pub fn shutdown() {
    if let Ok(mut st) = STATE.lock() {
        kill_child(&mut st);
    }
}
