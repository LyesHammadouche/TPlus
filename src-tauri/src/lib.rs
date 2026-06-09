mod local_llm;

use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager,
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Debug, Serialize, Deserialize)]
struct AiRequest {
    provider: String,
    api_url: String,
    api_key: String,
    model: String,
    system_prompt: String,
    user_text: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ClaudePayload {
    model: String,
    system: String,
    messages: Vec<ChatMessage>,
    max_tokens: u32,
    temperature: f32,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAIPayload {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    temperature: f32,
}

#[derive(Debug, Serialize, Deserialize)]
struct AiRefineRequest {
    provider: String,
    api_url: String,
    api_key: String,
    model: String,
    system_prompt: String,
    current_result: String,
    feedback: String,
}

struct StoredClipboard(Mutex<String>);

#[tauri::command]
async fn call_ai(request: AiRequest) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    log::info!("call_ai: provider={}, model={}, url={}", request.provider, request.model, request.api_url);

    let (body, headers) = if request.provider == "Claude" {
        let payload = ClaudePayload {
            model: request.model.clone(),
            system: format!("{} IMPORTANT: You are a direct text transformation API. You MUST output ONLY the final transformed raw text. Do NOT wrap your response in quotes, markdown blocks, or code blocks. Do NOT include ANY conversational text, greetings, explanations, or notes.", request.system_prompt),
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: request.user_text.clone(),
            }],
            max_tokens: 4096,
            temperature: 0.5,
        };

        let mut h = HashMap::new();
        h.insert("x-api-key", request.api_key.clone());
        h.insert("anthropic-version", "2023-06-01".to_string());
        h.insert("content-type", "application/json".to_string());

        (serde_json::to_string(&payload).map_err(|e| e.to_string())?, h)
    } else {
        let system_prompt = format!("{} IMPORTANT: You are a direct text transformation API. You MUST output ONLY the final transformed raw text. Do NOT wrap your response in quotes, markdown blocks, or code blocks. Do NOT include ANY conversational text, greetings, explanations, or notes.", request.system_prompt);

        let payload = OpenAIPayload {
            model: request.model.clone(),
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: system_prompt,
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: request.user_text.clone(),
                },
            ],
            stream: false,
            temperature: 0.5,
        };

        let mut h = HashMap::new();
        h.insert("Authorization", format!("Bearer {}", request.api_key));
        h.insert("Content-Type", "application/json; charset=utf-8".to_string());
        if request.provider == "OpenRouter" {
            h.insert("HTTP-Referer", "http://localhost".to_string());
            h.insert("X-Title", "TPlus".to_string());
        }

        (serde_json::to_string(&payload).map_err(|e| e.to_string())?, h)
    };

    let mut req = client.post(&request.api_url);
    for (k, v) in &headers {
        req = req.header(*k, v);
    }

    let response = req
        .body(body)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    let status = response.status();
    let response_text = response.text().await.map_err(|e| e.to_string())?;

    if !status.is_success() {
        return Err(format!("API Error {}: {}", status.as_u16(), &response_text[..200.min(response_text.len())]));
    }

    let json: serde_json::Value = serde_json::from_str(&response_text).map_err(|e| e.to_string())?;

    let result = if request.provider == "Claude" {
        json["content"][0]["text"].as_str().unwrap_or("").to_string()
    } else {
        json["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string()
    };

    if result.is_empty() {
        Err(format!("Empty response from API: {}", &response_text[..300.min(response_text.len())]))
    } else {
        Ok(result)
    }
}

#[tauri::command]
async fn call_ai_refine(request: AiRefineRequest) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    log::info!("call_ai_refine: provider={}, model={}", request.provider, request.model);

    let strict_suffix = " IMPORTANT: You are a direct text transformation API. You MUST output ONLY the final transformed raw text. Do NOT wrap your response in quotes, markdown blocks, or code blocks. Do NOT include ANY conversational text, greetings, explanations, or notes.";
    let full_system = format!("{}{}", request.system_prompt, strict_suffix);

    let (body, headers) = if request.provider == "Claude" {
        let payload = ClaudePayload {
            model: request.model.clone(),
            system: full_system,
            messages: vec![
                ChatMessage { role: "user".into(), content: request.current_result.clone() },
                ChatMessage { role: "assistant".into(), content: request.current_result.clone() },
                ChatMessage { role: "user".into(), content: request.feedback.clone() },
            ],
            max_tokens: 4096,
            temperature: 0.5,
        };

        let mut h = HashMap::new();
        h.insert("x-api-key", request.api_key.clone());
        h.insert("anthropic-version", "2023-06-01".to_string());
        h.insert("content-type", "application/json".to_string());

        (serde_json::to_string(&payload).map_err(|e| e.to_string())?, h)
    } else {
        let payload = OpenAIPayload {
            model: request.model.clone(),
            messages: vec![
                ChatMessage { role: "system".into(), content: full_system },
                ChatMessage { role: "user".into(), content: request.current_result.clone() },
                ChatMessage { role: "assistant".into(), content: request.current_result.clone() },
                ChatMessage { role: "user".into(), content: request.feedback.clone() },
            ],
            stream: false,
            temperature: 0.5,
        };

        let mut h = HashMap::new();
        h.insert("Authorization", format!("Bearer {}", request.api_key));
        h.insert("Content-Type", "application/json; charset=utf-8".to_string());
        if request.provider == "OpenRouter" {
            h.insert("HTTP-Referer", "http://localhost".to_string());
            h.insert("X-Title", "TPlus".to_string());
        }

        (serde_json::to_string(&payload).map_err(|e| e.to_string())?, h)
    };

    let mut req = client.post(&request.api_url);
    for (k, v) in &headers {
        req = req.header(*k, v);
    }

    let response = req.body(body).send().await.map_err(|e| format!("Request failed: {}", e))?;

    let status = response.status();
    let response_text = response.text().await.map_err(|e| e.to_string())?;

    if !status.is_success() {
        return Err(format!("API Error {}: {}", status.as_u16(), &response_text[..200.min(response_text.len())]));
    }

    let json: serde_json::Value = serde_json::from_str(&response_text).map_err(|e| e.to_string())?;

    let result = if request.provider == "Claude" {
        json["content"][0]["text"].as_str().unwrap_or("").to_string()
    } else {
        json["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string()
    };

    if result.is_empty() {
        Err(format!("Empty response from API: {}", &response_text[..300.min(response_text.len())]))
    } else {
        Ok(result)
    }
}

#[cfg(target_os = "windows")]
extern "system" {
    fn GetAsyncKeyState(vKey: i32) -> i16;
    fn GetForegroundWindow() -> isize;
    fn SetForegroundWindow(hWnd: isize) -> i32;
}

#[cfg(target_os = "windows")]
const VK_CONTROL: i32 = 0x11;
#[cfg(target_os = "windows")]
const VK_SHIFT: i32 = 0x10;
#[cfg(target_os = "windows")]
const VK_MENU: i32 = 0x12; // Alt key

// === Mouse hotkey support (Windows low-level hook) ===
#[cfg(target_os = "windows")]
const WH_MOUSE_LL: i32 = 14;
#[cfg(target_os = "windows")]
const WM_MBUTTONDOWN: u32 = 0x0207;
#[cfg(target_os = "windows")]
const WM_XBUTTONDOWN: u32 = 0x020B;

#[cfg(target_os = "windows")]
#[repr(C)]
struct MsllHookStruct {
    pt_x: i32,
    pt_y: i32,
    mouse_data: u32,
    flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[cfg(target_os = "windows")]
static MOUSE_HOOK: AtomicIsize = AtomicIsize::new(0);
#[cfg(target_os = "windows")]
static MOUSE_MODS: AtomicU32 = AtomicU32::new(0);
#[cfg(target_os = "windows")]
static MOUSE_BTN: AtomicU32 = AtomicU32::new(0);
#[cfg(target_os = "windows")]
static MOUSE_TRIGGERED: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "windows")]
extern "system" {
    fn SetWindowsHookExW(
        idHook: i32,
        lpfn: Option<unsafe extern "system" fn(i32, usize, isize) -> isize>,
        hMod: isize,
        dwThreadId: u32,
    ) -> isize;
    fn CallNextHookEx(hhk: isize, nCode: i32, wParam: usize, lParam: isize) -> isize;
    fn UnhookWindowsHookEx(hhk: isize) -> i32;
    fn GetModuleHandleW(lpModuleName: *const u16) -> isize;
    fn GetMessageW(lpMsg: *mut u8, hWnd: isize, wMsgFilterMin: u32, wMsgFilterMax: u32) -> i32;
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn mouse_hook_proc(ncode: i32, wparam: usize, lparam: isize) -> isize {
    if ncode >= 0 {
        let target_btn = MOUSE_BTN.load(Ordering::SeqCst);
        if target_btn != 0 {
            let msg = wparam as u32;
            let info = &*(lparam as *const MsllHookStruct);

            let matches_btn = match target_btn {
                1 => msg == WM_MBUTTONDOWN,
                2 | 3 => {
                    if msg == WM_XBUTTONDOWN {
                        let xbtn = (info.mouse_data >> 16) & 0xFFFF;
                        (target_btn - 1) as u32 == xbtn
                    } else {
                        false
                    }
                }
                _ => false,
            };

            if matches_btn {
                let target_mods = MOUSE_MODS.load(Ordering::SeqCst);
                let mut actual_mods = 0u32;
                if (GetAsyncKeyState(VK_CONTROL) as u16 & 0x8000) != 0 {
                    actual_mods |= 0x01;
                }
                if (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0 {
                    actual_mods |= 0x02;
                }
                if (GetAsyncKeyState(VK_MENU) as u16 & 0x8000) != 0 {
                    actual_mods |= 0x04;
                }

                if actual_mods == target_mods {
                    let fg = GetForegroundWindow();
                    SOURCE_WINDOW.store(fg, Ordering::SeqCst);
                    SHORTCUT_TRIGGERED.store(true, Ordering::SeqCst);
                    MOUSE_TRIGGERED.store(true, Ordering::SeqCst);
                }
            }
        }
    }

    CallNextHookEx(
        MOUSE_HOOK.load(Ordering::SeqCst),
        ncode,
        wparam,
        lparam,
    )
}

#[cfg(target_os = "windows")]
fn start_mouse_hook(app: tauri::AppHandle) {
    let app_relay = app.clone();

    std::thread::spawn(move || {
        let module = unsafe { GetModuleHandleW(std::ptr::null()) };
        if module == 0 {
            log::error!("mouse hook: GetModuleHandleW failed");
            return;
        }

        let hook = unsafe {
            SetWindowsHookExW(
                WH_MOUSE_LL,
                Some(mouse_hook_proc),
                module,
                0,
            )
        };

        if hook == 0 {
            log::error!("mouse hook: SetWindowsHookExW failed");
            return;
        }

        MOUSE_HOOK.store(hook, Ordering::SeqCst);
        log::info!("mouse hook: installed successfully");

        let mut msg = [0u8; 64];
        while unsafe { GetMessageW(msg.as_mut_ptr(), 0, 0, 0) } > 0 {}

        unsafe { UnhookWindowsHookEx(hook) };
        MOUSE_HOOK.store(0, Ordering::SeqCst);
        log::info!("mouse hook: uninstalled");
    });

    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(50));
        if MOUSE_TRIGGERED.swap(false, Ordering::SeqCst) {
            if let Some(overlay) = app_relay.get_webview_window("overlay") {
                let _ = overlay.show();
            }
            let _ = app_relay.emit("trigger-shortcut", ());
        }
    });
}

#[cfg(not(target_os = "windows"))]
fn start_mouse_hook(_app: tauri::AppHandle) {}

#[tauri::command]
fn register_mouse_hotkey(hotkey: String) -> Result<String, String> {
    if hotkey.is_empty() {
        MOUSE_MODS.store(0, Ordering::SeqCst);
        MOUSE_BTN.store(0, Ordering::SeqCst);
        log::info!("Mouse hotkey cleared");
        return Ok(String::new());
    }

    let tokens: Vec<&str> = hotkey.split('+').collect();
    let mut mods = 0u32;
    let mut btn = 0u32;

    for token in tokens {
        match token.trim().to_uppercase().as_str() {
            "CONTROL" | "CTRL" => mods |= 0x01,
            "SHIFT" => mods |= 0x02,
            "ALT" => mods |= 0x04,
            "MIDDLECLICK" | "MIDDLE" => btn = 1,
            "XBUTTON1" | "X1" => btn = 2,
            "XBUTTON2" | "X2" => btn = 3,
            other => return Err(format!("Unknown token in mouse hotkey: {}", other)),
        }
    }

    if btn == 0 {
        return Err("No mouse button specified".to_string());
    }

    MOUSE_MODS.store(mods, Ordering::SeqCst);
    MOUSE_BTN.store(btn, Ordering::SeqCst);
    log::info!("Mouse hotkey set: {}", hotkey);
    Ok(hotkey)
}

#[tauri::command]
async fn capture_selection(app: tauri::AppHandle) -> Result<String, String> {
    let app_handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        capture_selection_blocking(app_handle)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn capture_selection_blocking(app: tauri::AppHandle) -> Result<String, String> {
    let clipboard = app.clipboard();

    let original_text = clipboard.read_text().unwrap_or_default();
    if let Some(state) = app.try_state::<StoredClipboard>() {
        *state.0.lock().unwrap() = original_text.clone();
    }

    #[cfg(target_os = "windows")]
    let source_window = SOURCE_WINDOW.load(Ordering::SeqCst);

    log::info!("capture_selection: starting. Original clipboard len={}, source_window={:?}", original_text.len(), source_window);

    let _ = clipboard.write_text("");

    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;

    #[cfg(target_os = "windows")]
    {
        let mut waited_ms = 0u32;
        for _ in 0..60 {
            let ctrl = unsafe { GetAsyncKeyState(VK_CONTROL) };
            let shift = unsafe { GetAsyncKeyState(VK_SHIFT) };
            let alt = unsafe { GetAsyncKeyState(VK_MENU) };

            let ctrl_down = (ctrl as u16 & 0x8000) != 0;
            let shift_down = (shift as u16 & 0x8000) != 0;
            let alt_down = (alt as u16 & 0x8000) != 0;

            if !ctrl_down && !shift_down && !alt_down {
                log::info!("capture_selection: all modifiers released after {}ms", waited_ms);
                break;
            }

            std::thread::sleep(std::time::Duration::from_millis(50));
            waited_ms += 50;
        }
        if waited_ms >= 3000 {
            log::warn!("capture_selection: timed out waiting for modifier release (3s)");
        }
    }

    std::thread::sleep(std::time::Duration::from_millis(100));

    enigo.key(Key::Shift, Direction::Release).ok();
    enigo.key(Key::Alt, Direction::Release).ok();
    enigo.key(Key::Meta, Direction::Release).ok();
    enigo.key(Key::Control, Direction::Release).ok();

    std::thread::sleep(std::time::Duration::from_millis(30));

    #[cfg(target_os = "windows")]
    {
        if source_window != 0 {
            log::info!("capture_selection: restoring focus to source window {:?}", source_window);
            unsafe { SetForegroundWindow(source_window); }
            std::thread::sleep(std::time::Duration::from_millis(150));
        } else {
            log::warn!("capture_selection: no source window saved!");
        }
    }

    log::info!("capture_selection: sending Ctrl+C now");
    enigo.key(Key::Control, Direction::Press).map_err(|e| e.to_string())?;
    enigo.key(Key::C, Direction::Click).map_err(|e| e.to_string())?;
    enigo.key(Key::Control, Direction::Release).map_err(|e| e.to_string())?;

    let mut selected = String::new();
    for i in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let text = clipboard.read_text().unwrap_or_default();
        if !text.is_empty() {
            selected = text;
            log::info!("capture_selection: Ctrl+C succeeded after {}ms", (i + 1) * 50);
            break;
        }
    }

    if selected.is_empty() {
        log::info!("capture_selection: Ctrl+C failed, trying Ctrl+Insert");
        enigo.key(Key::Control, Direction::Press).ok();
        enigo.key(Key::Insert, Direction::Click).ok();
        enigo.key(Key::Control, Direction::Release).ok();

        for i in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            let text = clipboard.read_text().unwrap_or_default();
            if !text.is_empty() {
                selected = text;
                log::info!("capture_selection: Ctrl+Insert succeeded after {}ms", (i + 1) * 50);
                break;
            }
        }
    }

    if selected.is_empty() {
        log::warn!("capture_selection: ALL copy methods failed. Falling back to original clipboard.");
        let _ = clipboard.write_text(&original_text);
        if !original_text.is_empty() {
            return Ok(original_text);
        }
    }

    Ok(selected)
}


#[tauri::command]
fn restore_clipboard(app: tauri::AppHandle) -> Result<(), String> {
    let clipboard = app.clipboard();
    
    if let Some(state) = app.try_state::<StoredClipboard>() {
        let stored = state.0.lock().unwrap().clone();
        let _ = clipboard.write_text(&stored);
    }
    
    Ok(())
}

#[tauri::command]
fn copy_to_clipboard(app: tauri::AppHandle, text: String) -> Result<(), String> {
    let clipboard = app.clipboard();
    clipboard.write_text(&text).map_err(|e| e.to_string())?;
    *LAST_OUTPUT.lock().unwrap() = text;
    Ok(())
}

#[tauri::command]
fn hide_overlay(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.set_always_on_top(false);
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn show_overlay(app: tauri::AppHandle, prompt_count: Option<u32>) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("overlay") {
        let count = prompt_count.unwrap_or(5);
        let items_h = count * 44;
        let extra_sep: u32 = if count > 3 { 12 } else { 0 };
        let total_h = 60 + 40 + 12 + items_h + extra_sep + 12 + 40 + 32;
        let height = total_h.max(200);

        use tauri::LogicalSize;
        let _ = window.set_size(LogicalSize::new(420u32, height));
        let _ = window.set_always_on_top(true);
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn paste_in_source(app: tauri::AppHandle) -> Result<(), String> {
    let _app_handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let source_window = SOURCE_WINDOW.load(Ordering::SeqCst);

        #[cfg(target_os = "windows")]
        {
            if source_window != 0 {
                unsafe { SetForegroundWindow(source_window); }
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
        }

        let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;

        enigo.key(Key::Control, Direction::Press).map_err(|e| e.to_string())?;
        enigo.key(Key::V, Direction::Click).map_err(|e| e.to_string())?;
        enigo.key(Key::Control, Direction::Release).map_err(|e| e.to_string())?;

        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

static CURRENT_HOTKEY: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new("Ctrl+Shift+Alt+K".to_string()));
static LAST_OUTPUT: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));

#[tauri::command]
fn register_hotkey(app: tauri::AppHandle, hotkey: String) -> Result<String, String> {
    let new_shortcut = hotkey.parse::<Shortcut>().map_err(|e| format!("Invalid shortcut '{}': {}", hotkey, e))?;

    let mut current = CURRENT_HOTKEY.lock().unwrap();
    let old_str = current.clone();

    if hotkey == old_str {
        return Ok(old_str);
    }

    let old_shortcut = old_str.parse::<Shortcut>().ok();
    if let Some(old) = old_shortcut {
        let _ = app.global_shortcut().unregister(old);
    }

    app.global_shortcut().register(new_shortcut)
        .map_err(|e| format!("Failed to register '{}': {}", hotkey, e))?;

    *current = hotkey.clone();
    log::info!("Hotkey changed: {} → {}", old_str, hotkey);
    Ok(hotkey)
}

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use once_cell::sync::Lazy;

static SHORTCUT_TRIGGERED: AtomicBool = AtomicBool::new(false);

// Stores the foreground window handle at the moment the shortcut fires (before overlay steals focus)
#[cfg(target_os = "windows")]
static SOURCE_WINDOW: AtomicIsize = AtomicIsize::new(0);

// Stores the pending navigation target for the main window ("settings" or "builder")
// Used to survive webview suspension in release builds.
static PENDING_NAV: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));

#[tauri::command]
fn check_shortcut() -> bool {
    // Read and immediately reset the flag
    SHORTCUT_TRIGGERED.swap(false, Ordering::SeqCst)
}

#[tauri::command]
fn check_nav() -> Option<String> {
    let mut nav = PENDING_NAV.lock().unwrap();
    if nav.is_empty() {
        None
    } else {
        let target = nav.clone();
        nav.clear();
        Some(target)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // When a second instance is launched, focus the existing main window
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
            log::info!("Second instance detected — focused existing window");
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(StoredClipboard(Mutex::new(String::new())))
        .invoke_handler(tauri::generate_handler![
            call_ai,
            call_ai_refine,
            capture_selection, 
            restore_clipboard,
            show_overlay,
            hide_overlay,
            copy_to_clipboard,
            check_shortcut,
            check_nav,
            paste_in_source,
            register_hotkey,
            register_mouse_hotkey,
            local_llm::download_model,
            local_llm::start_local_llm,
            local_llm::stop_local_llm,
            local_llm::check_local_llm,
            local_llm::get_local_model_path
        ])
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        // 1. Save which window is currently focused (Chrome, etc.)
                        //    BEFORE showing our overlay, so capture_selection can restore it.
                        #[cfg(target_os = "windows")]
                        {
                            let fg = unsafe { GetForegroundWindow() };
                            SOURCE_WINDOW.store(fg, Ordering::SeqCst);
                            log::info!("Shortcut pressed - saved source window {:?}", fg);
                        }
                        
                        SHORTCUT_TRIGGERED.store(true, Ordering::SeqCst);
                        
                        // Wake the overlay webview from suspension.
                        // On Windows, WebView2 throttles/suspends hidden webviews,
                        // which kills the JS poller and event listeners.
                        // Showing the window here ensures the webview is alive
                        // when check_shortcut / trigger-shortcut is processed.
                        if let Some(overlay) = app.get_webview_window("overlay") {
                            let _ = overlay.show();
                        }
                        
                        let _ = app.emit("trigger-shortcut", ());
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--autostarted"])))
        .setup(|app| {
            // Enable logging in both debug and release for diagnostics
            app.handle().plugin(
                tauri_plugin_log::Builder::default()
                    .level(log::LevelFilter::Info)
                    .build(),
            )?;

            // Log window status
            if let Some(_window) = app.get_webview_window("overlay") {
                log::info!("Overlay window found at startup");
            } else {
                log::warn!("Overlay window NOT found at startup");
            }

            if let Some(window) = app.get_webview_window("main") {
                log::info!("Main window found at startup");
                
                // CRITICAL: Intercept the close button (X) to HIDE instead of DESTROY.
                // If the window is destroyed, get_webview_window("main") returns None
                // and the tray menu can never open it again (one-shot bug).
                let w = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = w.hide();
                        log::info!("Main window close intercepted → hidden instead of destroyed");
                    }
                });
            }

            // Register global shortcut
            match "Ctrl+Shift+Alt+K".parse::<Shortcut>() {
                Ok(shortcut) => {
                    match app.global_shortcut().register(shortcut) {
                        Ok(_) => log::info!("Shortcut Ctrl+Shift+Alt+K registered successfully"),
                        Err(e) => log::error!("Failed to register shortcut: {}", e),
                    }
                }
                Err(_) => log::error!("Failed to parse shortcut string"),
            }

            // Start low-level mouse hook for mouse hotkey support
            start_mouse_hook(app.handle().clone());

            let _icon = app.default_window_icon().cloned()
                .expect("default window icon should be set in tauri.conf.json");

            let tray_icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-icon.png"))
                .expect("failed to load tray icon");

            let manage_prompts = MenuItem::with_id(app, "manage_prompts", "Manage Prompts", true, None::<&str>)?;
            let settings_item = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let copy_last = MenuItem::with_id(app, "copy_last", "Copy Last Result", true, None::<&str>)?;
            let separator = MenuItem::with_id(app, "sep", "─────────", false, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&manage_prompts, &settings_item, &copy_last, &separator, &quit])?;

            let _ = TrayIconBuilder::new()
                .icon(tray_icon)
                .menu(&menu)
                .tooltip("TPlus")
                .on_menu_event(move |app, event| {
                    match event.id().as_ref() {
                        "manage_prompts" => {
                            *PENDING_NAV.lock().unwrap() = "builder".to_string();
                            let _ = app.emit("navigate", "builder");
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.unminimize();
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "settings" => {
                            *PENDING_NAV.lock().unwrap() = "settings".to_string();
                            let _ = app.emit("navigate", "settings");
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.unminimize();
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "copy_last" => {
                            let text = LAST_OUTPUT.lock().unwrap().clone();
                            if !text.is_empty() {
                                let clipboard = app.clipboard();
                                let _ = clipboard.write_text(&text);
                                log::info!("Copied last result ({} chars) to clipboard", text.len());
                            }
                        }
                        "quit" => {
                            local_llm::shutdown();
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
