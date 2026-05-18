// 全局快捷键模块
// Tauri v2 API：Builder::with_handler 做统一分发，register/unregister 动态注册。
// 通过 DISPATCH_MAP 将 (Modifiers, Code) 映射到 action 名，handler 中查表分发。

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Mutex;

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

use crate::models::AppSettings;

/// (modifiers, code) → action 分发映射
type DispatchKey = (Modifiers, Code);
static DISPATCH_MAP: std::sync::LazyLock<Mutex<HashMap<DispatchKey, String>>> =
    std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));

/// 将 "Control+Shift+D" 格式字符串解析为 (Modifiers, Code)
pub fn parse_shortcut(s: &str) -> Option<(Modifiers, Code)> {
    let parts: Vec<&str> = s.split('+').collect();
    let mut modifiers = Modifiers::empty();
    let mut code: Option<Code> = None;

    for part in &parts {
        match *part {
            "Control" | "Ctrl" => modifiers |= Modifiers::CONTROL,
            "Shift" => modifiers |= Modifiers::SHIFT,
            "Alt" => modifiers |= Modifiers::ALT,
            "Super" | "Meta" | "Win" => modifiers |= Modifiers::SUPER,
            key_name => {
                // 先尝试 "KeyX" 格式，再尝试原始名称
                let code_str = format!("Key{}", key_name);
                code = Code::from_str(&code_str)
                    .or_else(|_| Code::from_str(key_name))
                    .ok();
            }
        }
    }

    Some((modifiers, code?))
}

/// 注册单个快捷键并更新 DISPATCH_MAP
pub fn register_single(app: &AppHandle, action: &str, shortcut_str: &str) -> Result<(), String> {
    let (mods, code) = parse_shortcut(shortcut_str)
        .ok_or_else(|| format!("无法解析快捷键: {}", shortcut_str))?;

    let shortcut = Shortcut::new(Some(mods), code);
    app.global_shortcut().register(shortcut)
        .map_err(|e| format!("注册快捷键 {} 失败: {}", shortcut_str, e))?;

    DISPATCH_MAP.lock().unwrap().insert((mods, code), action.to_string());
    log::info!("快捷键 {} ({}) 注册成功", action, shortcut_str);
    Ok(())
}

/// 注销单个快捷键并从 DISPATCH_MAP 移除
pub fn unregister_single(app: &AppHandle, shortcut_str: &str) {
    if let Some((mods, code)) = parse_shortcut(shortcut_str) {
        match app.global_shortcut().unregister(Shortcut::new(Some(mods), code)) {
            Ok(_) => {
                DISPATCH_MAP.lock().unwrap().remove(&(mods, code));
                log::info!("快捷键 {} 已注销", shortcut_str);
            }
            Err(e) => log::warn!("注销快捷键 {} 失败: {}", shortcut_str, e),
        }
    }
}

/// 启动时从 settings 加载所有快捷键（失败不阻塞启动）
pub fn reload_all(app: &AppHandle, settings: &AppSettings) {
    let _ = app.global_shortcut().unregister_all();
    DISPATCH_MAP.lock().unwrap().clear();

    let _ = register_single(app, "drag", &settings.shortcut_toggle_drag);
    let _ = register_single(app, "level", &settings.shortcut_toggle_level);
    let _ = register_single(app, "click_through", &settings.shortcut_toggle_click_through);
}

/// 在 with_handler 中调用——查 DISPATCH_MAP 分发到对应 toggle 函数
pub fn dispatch(app: &AppHandle, modifiers: Modifiers, code: Code) {
    let map = DISPATCH_MAP.lock().unwrap();
    let action = map.get(&(modifiers, code)).cloned();
    drop(map);

    match action.as_deref() {
        Some("drag") => toggle_drag(app),
        Some("level") => toggle_window_level(app),
        Some("click_through") => toggle_click_through(app),
        _ => {}
    }
}

/// 切换禁止拖动
pub fn toggle_drag(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match crate::data::load_app_settings(app.clone()).await {
            Ok(mut settings) => {
                settings.disable_drag = !settings.disable_drag;
                log::info!("快捷键: 禁止拖动已切换为 {}", settings.disable_drag);
                let _ = crate::data::save_app_settings(app, settings).await;
            }
            Err(e) => log::error!("快捷键切换拖动失败: {}", e),
        }
    });
}

/// 切换窗口层级: always_on_top ↔ always_on_bottom
pub fn toggle_window_level(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match crate::data::load_app_settings(app.clone()).await {
            Ok(mut settings) => {
                let old_level = settings.window_level.clone();
                settings.window_level = match settings.window_level.as_str() {
                    "always_on_top" => "always_on_bottom".to_string(),
                    _ => "always_on_top".to_string(),
                };
                log::info!("快捷键: 窗口层级 {} -> {}", old_level, settings.window_level);
                let _ = crate::data::save_app_settings(app, settings).await;
            }
            Err(e) => log::error!("快捷键切换窗口层级失败: {}", e),
        }
    });
}

/// 切换鼠标穿透
pub fn toggle_click_through(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match crate::data::load_app_settings(app.clone()).await {
            Ok(mut settings) => {
                settings.click_through = !settings.click_through;
                log::info!("快捷键: 鼠标穿透已切换为 {}", settings.click_through);
                let _ = crate::data::save_app_settings(app, settings).await;
            }
            Err(e) => log::error!("快捷键切换鼠标穿透失败: {}", e),
        }
    });
}
