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

struct StoredClipboard(Mutex<String>);

#[tauri::command]
async fn call_ai(request: AiRequest) -> Result<String, String> {
    let client = reqwest::Client::new();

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
            h.insert("X-Title", "MousePrompt".to_string());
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

#[tauri::command]
fn capture_selection(app: tauri::AppHandle) -> Result<String, String> {
    let clipboard = app.clipboard();
    
    // 1. Save original clipboard for fallback
    let original_text = clipboard.read_text().unwrap_or_default();
    if let Some(state) = app.try_state::<StoredClipboard>() {
        *state.0.lock().unwrap() = original_text.clone();
    }
    
    // 2. Get the source window handle saved by the shortcut handler
    //    (it captured GetForegroundWindow BEFORE showing the overlay)
    #[cfg(target_os = "windows")]
    let source_window = SOURCE_WINDOW.load(Ordering::SeqCst);
    
    log::info!("capture_selection: starting. Original clipboard len={}, source_window={:?}", original_text.len(), source_window);
    
    // 3. Clear clipboard to detect new content
    let _ = clipboard.write_text("");
    
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    
    // 4. ACTIVELY wait for ALL physical modifier keys to be released.
    //    GetAsyncKeyState bit 0x8000 = key is currently pressed.
    //    Poll every 50ms, max 3 seconds (60 iterations).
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
    
    // 5. Settle time after physical release
    std::thread::sleep(std::time::Duration::from_millis(100));
    
    // 6. Synthetically release all modifiers to clean OS input queue
    enigo.key(Key::Shift, Direction::Release).ok();
    enigo.key(Key::Alt, Direction::Release).ok();
    enigo.key(Key::Meta, Direction::Release).ok();
    enigo.key(Key::Control, Direction::Release).ok();
    
    std::thread::sleep(std::time::Duration::from_millis(30));
    
    // 7. CRITICAL: Restore focus to the SOURCE window (Chrome etc.)
    //    The overlay stole focus when it was shown to wake the webview.
    //    We MUST give focus back so Ctrl+C goes to the right window.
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
    
    // 8. Inject Ctrl+C (Key::C = VK_C, layout-independent)
    log::info!("capture_selection: sending Ctrl+C now");
    enigo.key(Key::Control, Direction::Press).map_err(|e| e.to_string())?;
    enigo.key(Key::C, Direction::Click).map_err(|e| e.to_string())?;
    enigo.key(Key::Control, Direction::Release).map_err(|e| e.to_string())?;
    
    // 9. Poll clipboard for new content (up to 1 second)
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
    
    // 10. Fallback: try Ctrl+Insert (universal copy alternative)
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
    
    // 11. Last resort: return original clipboard content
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
    Ok(())
}

#[tauri::command]
fn hide_overlay(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("overlay") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn show_overlay(app: tauri::AppHandle, prompt_count: Option<u32>) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("overlay") {
        // Dynamically size window to fit content
        let count = prompt_count.unwrap_or(5);
        // Header(60) + Preview(40) + Sep(12) + Items(count*44) + extra sep if >3(12) + Sep(12) + Footer(40) + padding(32)
        let items_h = count * 44;
        let extra_sep: u32 = if count > 3 { 12 } else { 0 };
        let total_h = 60 + 40 + 12 + items_h + extra_sep + 12 + 40 + 32;
        let height = total_h.max(200);

        use tauri::LogicalSize;
        let _ = window.set_size(LogicalSize::new(420u32, height));
        let _ = window.center();
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

static SHORTCUT_TRIGGERED: AtomicBool = AtomicBool::new(false);

// Stores the foreground window handle at the moment the shortcut fires (before overlay steals focus)
#[cfg(target_os = "windows")]
static SOURCE_WINDOW: AtomicIsize = AtomicIsize::new(0);

#[tauri::command]
fn check_shortcut() -> bool {
    // Read and immediately reset the flag
    SHORTCUT_TRIGGERED.swap(false, Ordering::SeqCst)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(StoredClipboard(Mutex::new(String::new())))
        .invoke_handler(tauri::generate_handler![
            call_ai, 
            capture_selection, 
            restore_clipboard,
            show_overlay,
            hide_overlay,
            copy_to_clipboard,
            check_shortcut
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
                        
                        // 2. Show overlay to wake the webview (release builds suspend hidden webviews).
                        //    This WILL steal focus, but capture_selection will restore it.
                        if let Some(window) = app.get_webview_window("overlay") {
                            let _ = window.show();
                            let _ = window.set_focus();
                            log::info!("Overlay shown to wake webview");
                        }
                        
                        let _ = app.emit("trigger-shortcut", ());
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_shell::init())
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

            if let Some(_window) = app.get_webview_window("main") {
                log::info!("Main window found at startup");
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

            let icon = app.default_window_icon().cloned()
                .expect("default window icon should be set in tauri.conf.json");

            let manage_prompts = MenuItem::with_id(app, "manage_prompts", "Manage Prompts", true, None::<&str>)?;
            let settings_item = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let separator = MenuItem::with_id(app, "sep", "─────────", false, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&manage_prompts, &settings_item, &separator, &quit])?;

            let _ = TrayIconBuilder::new()
                .icon(icon)
                .menu(&menu)
                .tooltip("Mouse Prompt")
                .on_menu_event(move |app, event| {
                    match event.id().as_ref() {
                        "manage_prompts" => {
                            let _ = app.emit("navigate", "builder");
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "settings" => {
                            let _ = app.emit("navigate", "settings");
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "quit" => {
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
