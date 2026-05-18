// 防止在Windows发布版本中出现额外的控制台窗口，请勿删除！！
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::CreateMutexW;
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::CloseHandle;
#[cfg(target_os = "windows")]
use std::ffi::OsStr;
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{Manager, Emitter};

// 模块声明
mod models;
mod data;
mod window;
mod system;
mod utils;
mod notification;

// 重新导出需要的类型和函数
use data::{
    save_todo_data,
    load_todo_data,
    set_todo_deadline,
    update_todo_text,
    save_todo_data_with_groups,
    load_todo_data_with_groups,
    save_group_data,
    load_group_data,
    save_app_settings,
    load_app_settings,
    apply_opacity,
    save_window_position,
    load_window_position,
};
use window::click_through::set_click_through;

// 创建一个全局变量来跟踪Win+D状态
static WIN_D_PRESSED: AtomicBool = AtomicBool::new(false);

// 创建全局变量来控制后台线程的退出
static NOTIFICATION_THREAD_RUNNING: AtomicBool = AtomicBool::new(true);
static WIND_RESTORE_THREAD_RUNNING: AtomicBool = AtomicBool::new(true);

// 创建全局变量来防止重复创建焦点恢复线程
static FOCUS_RESTORE_THREAD_RUNNING: AtomicBool = AtomicBool::new(false);

// 创建全局变量来标识应用是否正在退出(用于区分最小化到托盘和真正退出)
static APP_IS_EXITING: AtomicBool = AtomicBool::new(false);

// Tauri 命令：获取应用版本
#[tauri::command]
async fn get_app_version(app: tauri::AppHandle) -> Result<String, String> {
    Ok(app.package_info().version.to_string())
}

// Tauri 命令：检查是否为开发模式
#[tauri::command]
async fn is_dev_mode() -> Result<bool, String> {
    Ok(cfg!(debug_assertions))
}

// Tauri 命令：退出应用
#[tauri::command]
async fn quit_app(app: tauri::AppHandle) -> Result<(), String> {
    log::info!("用户请求退出应用");
    
    // 设置退出标志,防止窗口关闭时被隐藏到托盘
    APP_IS_EXITING.store(true, Ordering::SeqCst);
    
    // 停止所有后台线程
    NOTIFICATION_THREAD_RUNNING.store(false, Ordering::SeqCst);
    WIND_RESTORE_THREAD_RUNNING.store(false, Ordering::SeqCst);
    log::info!("已发送停止信号给所有后台线程");
    
    // 等待线程退出（最多等待1秒）
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        if !NOTIFICATION_THREAD_RUNNING.load(Ordering::SeqCst) 
           && !WIND_RESTORE_THREAD_RUNNING.load(Ordering::SeqCst) {
            break;
        }
    }
    
    // 关闭所有窗口
    if let Some(main_window) = app.get_webview_window("main") {
        let _ = main_window.close();
    }
    if let Some(settings_window) = app.get_webview_window("settings") {
        let _ = settings_window.close();
    }
    
    // 移除托盘图标
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_visible(false);
    }
    
    log::info!("应用正常退出");
    
    // 强制终止当前进程及其所有子进程
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        // 获取当前进程ID
        let current_pid = std::process::id();
        log::info!("当前进程ID: {}", current_pid);
        
        // 使用taskkill强制终止进程树
        let _ = Command::new("taskkill")
            .args(&["/F", "/PID", &current_pid.to_string(), "/T"])
            .spawn();
    }
    
    // 退出应用
    app.exit(0);
    
    // 双重保险:强制终止进程
    std::process::exit(0);
}

// Tauri 命令：强制退出应用(用于安装程序等外部调用)
#[tauri::command]
async fn force_quit_app(app: tauri::AppHandle) -> Result<(), String> {
    log::info!("收到强制退出请求(可能是安装程序)");
    
    // 设置退出标志
    APP_IS_EXITING.store(true, Ordering::SeqCst);
    
    // 立即停止所有后台线程
    NOTIFICATION_THREAD_RUNNING.store(false, Ordering::SeqCst);
    WIND_RESTORE_THREAD_RUNNING.store(false, Ordering::SeqCst);
    
    // 等待线程退出
    std::thread::sleep(std::time::Duration::from_millis(300));
    
    // 强制关闭所有窗口
    if let Some(main_window) = app.get_webview_window("main") {
        let _ = main_window.close();
    }
    if let Some(settings_window) = app.get_webview_window("settings") {
        let _ = settings_window.close();
    }
    
    // 移除托盘图标
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_visible(false);
    }
    
    log::info!("应用强制退出");
    
    // 强制终止当前进程及其所有子进程
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let current_pid = std::process::id();
        log::info!("强制终止进程ID: {}", current_pid);
        
        let _ = Command::new("taskkill")
            .args(&["/F", "/PID", &current_pid.to_string(), "/T"])
            .spawn();
    }
    
    app.exit(0);
    std::process::exit(0);
}

// Tauri 命令：发送主题更改事件
#[tauri::command]
async fn emit_theme_changed(app: tauri::AppHandle, theme: String) -> Result<(), String> {
    app.emit("theme-changed", theme).map_err(|e| e.to_string())?;
    Ok(())
}

// Tauri 命令：发送高优先级颜色更改事件
#[tauri::command]
async fn emit_priority_color_changed(app: tauri::AppHandle, color: String) -> Result<(), String> {
    app.emit("priority-color-changed", color).map_err(|e| e.to_string())?;
    Ok(())
}

// Tauri 命令：测试通知功能
#[tauri::command]
async fn test_notification(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    
    log::info!("测试通知功能");
    
    app.notification()
        .builder()
        .title("DeskHive 测试通知")
        .body("通知功能正常工作！")
        .show()
        .map_err(|e| {
            log::error!("发送通知失败: {}", e);
            e.to_string()
        })?;
    
    // 播放系统提示音
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC};
        use windows::core::PCWSTR;
        
        unsafe {
            let sound_alias = "SystemNotification\0".encode_utf16().collect::<Vec<u16>>();
            let _ = PlaySoundW(
                PCWSTR(sound_alias.as_ptr()),
                None,
                SND_ALIAS | SND_ASYNC
            );
        }
    }
    
    Ok(())
}

// Tauri 命令：打开日志文件
#[tauri::command]
async fn open_log_file(app: tauri::AppHandle) -> Result<(), String> {
    use std::process::Command;
    
    let log_dir = app.path().app_log_dir().map_err(|e| {
        log::error!("获取日志目录失败: {}", e);
        e.to_string()
    })?;
    
    log::info!("打开日志目录: {:?}", log_dir);
    
    // 在 Windows 上使用 explorer 打开日志目录
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(log_dir)
            .spawn()
            .map_err(|e| {
                log::error!("打开日志目录失败: {}", e);
                format!("无法打开日志目录: {}", e)
            })?;
    }
    
    // 在 macOS 上使用 open 命令
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(log_dir)
            .spawn()
            .map_err(|e| {
                log::error!("打开日志目录失败: {}", e);
                format!("无法打开日志目录: {}", e)
            })?;
    }
    
    // 在 Linux 上使用 xdg-open 命令
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(log_dir)
            .spawn()
            .map_err(|e| {
                log::error!("打开日志目录失败: {}", e);
                format!("无法打开日志目录: {}", e)
            })?;
    }
    
    Ok(())
}

// Tauri 命令：获取日志文件路径
#[tauri::command]
async fn get_log_path(app: tauri::AppHandle) -> Result<String, String> {
    let log_dir = app.path().app_log_dir().map_err(|e| {
        log::error!("获取日志目录失败: {}", e);
        e.to_string()
    })?;
    
    Ok(log_dir.to_string_lossy().to_string())
}

// 检查是否已经有一个实例在运行
#[cfg(target_os = "windows")]
fn is_single_instance() -> bool {
    unsafe {
        let app_name = "DeskHive_Single_Instance_Mutex";
        let wide_name: Vec<u16> = OsStr::new(app_name).encode_wide().chain(Some(0)).collect();
        
        let mutex = CreateMutexW(
            None,
            true,
            windows::core::PCWSTR(wide_name.as_ptr()),
        );
        
        match mutex {
            Ok(handle) => {
                let last_error = windows::Win32::Foundation::GetLastError();
                if last_error.0 == 183 { // ERROR_ALREADY_EXISTS
                    let _ = CloseHandle(handle);
                    log::warn!("检测到应用已在运行，退出当前实例");
                    return false; // 已经存在实例
                }
                log::info!("单实例检查通过");
                true // 没有其他实例在运行
            }
            Err(e) => {
                log::error!("创建互斥锁失败: {:?}", e);
                false // 创建互斥锁失败
            }
        }
    }
}

// Tauri 命令：开始录制快捷键（仅注销指定快捷键）
#[tauri::command]
async fn start_hotkey_recording(app: tauri::AppHandle, action: String) -> Result<(), String> {
    let settings = load_app_settings(app.clone()).await?;
    let old = match action.as_str() {
        "drag" => &settings.shortcut_toggle_drag,
        "level" => &settings.shortcut_toggle_level,
        "click_through" => &settings.shortcut_toggle_click_through,
        _ => return Err(format!("未知快捷键类型: {}", action)),
    };
    system::hotkey::unregister_single(&app, old);
    log::info!("录制快捷键 {}，已注销旧快捷键: {}", action, old);
    Ok(())
}

// Tauri 命令：停止录制快捷键（注册新快捷键并持久化）
#[tauri::command]
async fn stop_hotkey_recording(
    app: tauri::AppHandle,
    action: String,
    shortcut: String,
) -> Result<(), String> {
    // 注册新快捷键（失败时通过 ? 将错误返回给前端）
    system::hotkey::register_single(&app, &action, &shortcut)?;
    // 更新设置并持久化
    let mut settings = load_app_settings(app.clone()).await?;
    match action.as_str() {
        "drag" => settings.shortcut_toggle_drag = shortcut.clone(),
        "level" => settings.shortcut_toggle_level = shortcut.clone(),
        "click_through" => settings.shortcut_toggle_click_through = shortcut.clone(),
        _ => return Err(format!("未知快捷键类型: {}", action)),
    };
    save_app_settings(app, settings).await?;
    log::info!("快捷键 {} 录制完成: {}", action, shortcut);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 检查是否已经有一个实例在运行
    #[cfg(target_os = "windows")]
    {
        if !is_single_instance() {
            // 已经有一个实例在运行，直接退出
            return;
        }
    }
    
    // 设置 panic hook 来记录崩溃日志
    std::panic::set_hook(Box::new(|panic_info| {
        let payload = panic_info.payload();
        let message = if let Some(s) = payload.downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else {
            "未知错误".to_string()
        };
        
        let location = if let Some(location) = panic_info.location() {
            format!("{}:{}:{}", location.file(), location.line(), location.column())
        } else {
            "未知位置".to_string()
        };
        
        eprintln!("应用崩溃！");
        eprintln!("错误信息: {}", message);
        eprintln!("位置: {}", location);
        
        // 尝试记录到日志（如果日志系统已初始化）
        log::error!("应用崩溃！错误: {} 位置: {}", message, location);
    }));
    
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    use tauri_plugin_global_shortcut::ShortcutState;
                    if event.state == ShortcutState::Pressed {
                        system::hotkey::dispatch(app, shortcut.mods, shortcut.key);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            // 数据相关命令
            save_todo_data, 
            load_todo_data,
            set_todo_deadline,
            update_todo_text,
            save_todo_data_with_groups,
            load_todo_data_with_groups,
            save_group_data,
            load_group_data,
            save_app_settings,
            load_app_settings,
            apply_opacity,
            save_window_position,
            load_window_position,
            
            // 窗口管理命令
            window::management::toggle_main_window,
            window::management::show_main_window,
            window::management::minimize_to_tray,
            window::management::restore_from_tray,
            window::management::open_settings_window,
            window::management::close_settings_window,
            window::management::reset_window_position,
            
            // 系统相关命令
            system::date_info::get_current_date,
            get_app_version,
            is_dev_mode,
            quit_app,
            force_quit_app,
            emit_theme_changed,
            emit_priority_color_changed,
            test_notification,
            open_log_file,
            get_log_path,
            start_hotkey_recording,
            stop_hotkey_recording
        ])
        .setup(|app| {
            // 初始化日志系统 - 保存到应用数据目录
            let log_dir = app.path().app_log_dir().expect("无法获取日志目录");
            
            // 确保日志目录存在
            if !log_dir.exists() {
                std::fs::create_dir_all(&log_dir).expect("无法创建日志目录");
            }
            
            // 配置日志插件
            app.handle().plugin(
                tauri_plugin_log::Builder::default()
                    .level(log::LevelFilter::Info)
                    .target(tauri_plugin_log::Target::new(
                        tauri_plugin_log::TargetKind::LogDir { file_name: Some("deskhive".to_string()) }
                    ))
                    .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepAll)
                    .max_file_size(5_000_000) // 5MB
                    .build(),
            )?;
            
            // 记录应用启动日志
            log::info!("DeskHive 应用启动");
            log::info!("日志目录: {:?}", log_dir);

            // 创建系统托盘
            system::tray::create_tray(app)?;

            // 启动通知检查定时器
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let notification_manager = notification::NotificationManager::new(app_handle);
                while NOTIFICATION_THREAD_RUNNING.load(Ordering::SeqCst) {
                    // 每分钟检查一次
                    tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                    // 再次检查退出标志，避免在退出时执行通知
                    if !NOTIFICATION_THREAD_RUNNING.load(Ordering::SeqCst) {
                        break;
                    }
                    notification_manager.check_and_notify().await;
                }
                log::info!("通知检查线程已退出");
            });

            // 获取主窗口
            if let Some(window) = app.get_webview_window("main") {
                // 同步加载并应用保存的设置和位置（在显示窗口之前）
                let app_handle = app.handle().clone();
                let window_clone = window.clone();

                // 先加载应用设置，用于后续应用透明度
                let loaded_settings = tauri::async_runtime::block_on(async {
                    load_app_settings(app_handle.clone()).await.ok()
                });

                // 注册全局快捷键（从这里获取用户自定义的快捷键配置）
                if let Some(ref settings) = loaded_settings {
                    system::hotkey::reload_all(app.handle(), settings);
                } else {
                    // 设置加载失败，使用默认快捷键
                    let defaults = crate::models::AppSettings::default();
                    system::hotkey::reload_all(app.handle(), &defaults);
                }
                
                // 使用阻塞调用确保在显示窗口前完成位置设置
                tauri::async_runtime::block_on(async {
                    // 默认总是加载和应用保存的位置
                    match load_window_position(app_handle.clone()).await {
                        Ok(Some(position)) => {
                            println!("加载保存的位置: ({}, {})", position.x, position.y);
                            // 如果有保存的位置，验证并修正位置确保窗口完全可见
                            let (fixed_x, fixed_y) = window::position::validate_and_fix_position(position.x, position.y);
                            
                            if let Err(e) = window_clone.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                                x: fixed_x,
                                y: fixed_y,
                            })) {
                                println!("设置窗口位置失败: {}", e);
                            } else {
                                println!("成功设置窗口位置: ({}, {})", fixed_x, fixed_y);
                            }
                            
                            // 如果位置被修正了，保存新的位置
                            if fixed_x != position.x || fixed_y != position.y {
                                let _ = save_window_position(app_handle.clone(), fixed_x, fixed_y).await;
                            }
                        }
                        Ok(None) => {
                            println!("首次启动，设置到右上角");
                            // 如果是第一次打开，设置到右上角
                            let (x, y) = window::position::get_top_right_position();
                            
                            if let Err(e) = window_clone.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                                x,
                                y,
                            })) {
                                println!("设置右上角位置失败: {}", e);
                            } else {
                                println!("成功设置右上角位置: ({}, {})", x, y);
                            }
                            
                            // 保存初始位置
                            let _ = save_window_position(app_handle.clone(), x, y).await;
                        }
                        Err(e) => {
                            println!("加载位置失败: {}, 使用右上角位置", e);
                            // 加载失败，使用右上角位置
                            let (x, y) = window::position::get_top_right_position();
                            let _ = window_clone.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                                x,
                                y,
                            }));
                        }
                    }
                });
                
                // 窗口已经在配置中设置为可见，直接获取焦点即可
                let _ = window.set_focus();
                
                // 延迟应用透明度和窗口层级设置，确保窗口完全初始化
                // 使用 tauri::async_runtime::spawn 代替 std::thread::spawn
                // 避免从非事件循环线程直接操作窗口导致与 tao 事件循环竞争
                if let Some(settings) = loaded_settings {
                    let window_for_settings = window.clone();
                    let opacity_value = settings.opacity;
                    let window_level = settings.window_level.clone();
                    let window_size = settings.window_size.clone();
                    let click_through = settings.click_through;
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                        
                        // 应用窗口尺寸
                        let (width, height) = match window_size.as_str() {
                            "x-small" => (260, 380),  // 最小
                            "small" => (280, 420),    // 小
                            "medium" => (330, 520),   // 中（默认）
                            "large" => (380, 620),    // 大
                            "x-large" => (430, 720),  // 最大
                            _ => (330, 520),          // 默认为中
                        };
                        if let Err(e) = window_for_settings.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                            width,
                            height,
                        })) {
                            println!("应用启动窗口尺寸失败: {}", e);
                        } else {
                            println!("成功应用启动窗口尺寸: {}x{}", width, height);
                        }
                        
                        // 应用透明度
                        if let Err(e) = window::opacity::set_window_opacity(&window_for_settings, opacity_value) {
                            println!("应用启动透明度失败: {}", e);
                        } else {
                            println!("成功应用启动透明度: {}", opacity_value);
                        }
                        
                        // 应用窗口层级
                        match window_level.as_str() {
                            "always_on_top" => {
                                #[cfg(target_os = "windows")]
                                {
                                    use windows::Win32::Foundation::HWND;
                                    use windows::Win32::UI::WindowsAndMessaging::{
                                        SetWindowPos, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SWP_NOACTIVATE
                                    };

                                    if let Ok(hwnd) = window_for_settings.hwnd() {
                                        unsafe {
                                            let window_hwnd = HWND(hwnd.0 as _);
                                            let _ = SetWindowPos(
                                                window_hwnd,
                                                HWND_TOPMOST,
                                                0, 0, 0, 0,
                                                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE
                                            );
                                        }
                                    }
                                }
                                let _ = window_for_settings.set_always_on_top(true);
                                println!("应用窗口层级: 置于顶层");
                            },
                            "always_on_bottom" => {
                                #[cfg(target_os = "windows")]
                                {
                                    use windows::Win32::Foundation::HWND;
                                    use windows::Win32::UI::WindowsAndMessaging::{
                                        SetWindowPos, HWND_BOTTOM, SWP_NOMOVE, SWP_NOSIZE, SWP_NOACTIVATE
                                    };
                                    
                                    if let Ok(hwnd) = window_for_settings.hwnd() {
                                        unsafe {
                                            let window_hwnd = HWND(hwnd.0 as _);
                                            let _ = SetWindowPos(
                                                window_hwnd,
                                                HWND_BOTTOM,
                                                0, 0, 0, 0,
                                                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE
                                            );
                                        }
                                    }
                                }
                                let _ = window_for_settings.set_always_on_top(false);
                                println!("应用窗口层级: 置于桌面");
                            },
                            _ => {
                                let _ = window_for_settings.set_always_on_top(false);
                                println!("应用窗口层级: 普通");
                            }
                        }

                        // 应用鼠标穿透设置
                        if let Err(e) = set_click_through(&window_for_settings, click_through) {
                            println!("应用启动鼠标穿透失败: {}", e);
                        } else {
                            println!("成功应用启动鼠标穿透: {}", click_through);
                        }
                    });
                }

                // 在Tauri 2.x中处理窗口事件
                #[cfg(target_os = "windows")]
                {
                    // 监听系统关闭请求 (WM_QUERYENDSESSION / WM_ENDSESSION)
                    // 
                    // 之前的实现使用独立的 GetMessageW 消息循环线程，这会与 tao 的事件循环
                    // 竞争分发窗口消息，导致 flush_paint_messages 断言失败崩溃。
                    //
                    // 现在改用创建一个隐藏的消息窗口（MessageWindow），使用 MsgWaitForMultipleObjects
                    // 来等待系统关闭消息，而不使用 GetMessageW/DispatchMessageW 分发消息。
                    // 这样不会与 tao 的事件循环产生竞争。
                    let app_handle_for_close = app.handle().clone();
                    std::thread::spawn(move || {
                        #[cfg(target_os = "windows")]
                        {
                            use windows::Win32::UI::WindowsAndMessaging::{
                                CreateWindowExW, DestroyWindow, DefWindowProcW,
                                RegisterClassExW, WM_QUERYENDSESSION, WM_ENDSESSION,
                                WNDCLASSEXW, WS_EX_NOACTIVATE,
                                WM_DESTROY,
                            };
                            use windows::Win32::Foundation::{HWND, WPARAM, LPARAM, LRESULT};
                            use windows::Win32::System::Threading::GetCurrentThreadId;
                            use windows::core::PCWSTR;

                            // 自定义窗口过程：处理 WM_DESTROY 并将其他消息传给 DefWindowProcW
                            unsafe extern "system" fn shutdown_wnd_proc(
                                hwnd: HWND,
                                msg: u32,
                                wparam: WPARAM,
                                lparam: LPARAM,
                            ) -> LRESULT {
                                if msg == WM_DESTROY {
                                    // 窗口被销毁，设置退出标志
                                    APP_IS_EXITING.store(true, Ordering::SeqCst);
                                }
                                DefWindowProcW(hwnd, msg, wparam, lparam)
                            }

                            unsafe {
                                // 注册一个隐藏窗口类
                                let class_name: Vec<u16> = "DeskHiveShutdownMonitor\0"
                                    .encode_utf16().collect();
                                
                                let wnd_class = WNDCLASSEXW {
                                    cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                                    lpfnWndProc: Some(shutdown_wnd_proc),
                                    lpszClassName: PCWSTR(class_name.as_ptr()),
                                    ..std::mem::zeroed()
                                };
                                
                                if RegisterClassExW(&wnd_class) == 0 {
                                    log::warn!("注册关闭监听窗口类失败");
                                    return;
                                }
                                
                                // 创建一个不可见的消息窗口
                                let hwnd = CreateWindowExW(
                                    WS_EX_NOACTIVATE,
                                    PCWSTR(class_name.as_ptr()),
                                    PCWSTR(class_name.as_ptr()),
                                    Default::default(),
                                    0, 0, 0, 0,
                                    HWND::default(),
                                    None,
                                    None,
                                    None,
                                );
                                
                                if hwnd.0 == 0 {
                                    log::warn!("创建关闭监听窗口失败");
                                    return;
                                }
                                
                                log::info!("系统关闭监听窗口已创建 (线程ID: {})", GetCurrentThreadId());
                                
                                // 使用 PeekMessageW + MsgWaitForMultipleObjects 来等待消息
                                // 关键：只处理 WM_QUERYENDSESSION/WM_ENDSESSION，
                                // 不调用 DispatchMessageW 分发其他消息，避免与 tao 竞争
                                use windows::Win32::UI::WindowsAndMessaging::{
                                    PeekMessageW, PM_REMOVE, PM_NOREMOVE,
                                    MsgWaitForMultipleObjects, QS_ALLEVENTS,
                                };
                                use windows::Win32::Foundation::WAIT_OBJECT_0;
                                
                                let mut msg = std::mem::zeroed();
                                
                                while !APP_IS_EXITING.load(Ordering::SeqCst) {
                                    // 等待消息到达（阻塞等待，不消耗 CPU）
                                    let wait_result = MsgWaitForMultipleObjects(
                                        None,
                                        None,
                                        5000, // 5秒超时，定期检查退出标志
                                        QS_ALLEVENTS,
                                    );
                                    
                                    if wait_result == WAIT_OBJECT_0 .0 {
                                        // 有消息到达，只 Peek 不 Dispatch
                                        while PeekMessageW(
                                            &mut msg,
                                            hwnd,
                                            0, 0,
                                            PM_NOREMOVE,
                                        ).as_bool() {
                                            // 检查是否是系统关闭消息
                                            if msg.message == WM_QUERYENDSESSION 
                                               || msg.message == WM_ENDSESSION {
                                                log::info!("收到系统关闭请求,准备退出应用");
                                                APP_IS_EXITING.store(true, Ordering::SeqCst);
                                                NOTIFICATION_THREAD_RUNNING.store(false, Ordering::SeqCst);
                                                WIND_RESTORE_THREAD_RUNNING.store(false, Ordering::SeqCst);
                                                
                                                // 移除消息并处理
                                                PeekMessageW(
                                                    &mut msg,
                                                    hwnd,
                                                    msg.message, msg.message,
                                                    PM_REMOVE,
                                                );
                                                
                                                // 异步调用退出
                                                let app = app_handle_for_close.clone();
                                                tauri::async_runtime::spawn(async move {
                                                    let _ = quit_app(app).await;
                                                });
                                                break;
                                            } else {
                                                // 非关闭消息：移除并丢弃，不分发
                                                // 这避免了与 tao 事件循环的竞争
                                                PeekMessageW(
                                                    &mut msg,
                                                    hwnd,
                                                    msg.message, msg.message,
                                                    PM_REMOVE,
                                                );
                                            }
                                        }
                                    }
                                    // 超时或等待失败：继续循环检查退出标志
                                }
                                
                                let _ = DestroyWindow(hwnd);
                                log::info!("系统关闭监听线程已退出");
                            }
                        }
                    });
                    
                    let win_handle = window.clone();
                    
                    // 监听窗口事件
                    let app_handle_for_events = app.handle().clone();
                    
                    window.on_window_event(move |event| {
                        match event {
                            // 检测窗口可见性变化
                            tauri::WindowEvent::Focused(focused) => {
                                if !focused {
                                    // 可能是Win+D被触发了或窗口失去焦点
                                    WIN_D_PRESSED.store(true, Ordering::SeqCst);

                                    // 只有在没有其他恢复线程运行时才创建新线程
                                    if !FOCUS_RESTORE_THREAD_RUNNING.load(Ordering::SeqCst) {
                                        FOCUS_RESTORE_THREAD_RUNNING.store(true, Ordering::SeqCst);
                                        
                                        // 使用 tauri::async_runtime::spawn 代替 std::thread::spawn
                                        // 避免从非事件循环线程直接调用 window.show() 导致
                                        // 与 tao 事件循环的 WM_PAINT 处理竞争
                                        let win = win_handle.clone();
                                        tauri::async_runtime::spawn(async move {
                                            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                                            if WIN_D_PRESSED.load(Ordering::SeqCst) {
                                                // 尝试恢复窗口，但不强制获取焦点
                                                let _ = win.show();
                                                WIN_D_PRESSED.store(false, Ordering::SeqCst);
                                            }
                                            FOCUS_RESTORE_THREAD_RUNNING.store(false, Ordering::SeqCst);
                                        });
                                    }
                                }
                            }
                            // 检测窗口移动事件 - 验证位置并保存
                            tauri::WindowEvent::Moved(position) => {
                                let app_handle = app_handle_for_events.clone();
                                let window = win_handle.clone();
                                let x = position.x;
                                let y = position.y;
                                
                                // 验证并修正位置
                                let (fixed_x, fixed_y) = window::position::validate_and_fix_position(x, y);
                                
                                // 如果位置被修正了，更新窗口位置
                                if fixed_x != x || fixed_y != y {
                                    let _ = window.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                                        x: fixed_x,
                                        y: fixed_y,
                                    }));
                                }
                                
                                // 异步保存位置
                                tauri::async_runtime::spawn(async move {
                                    let _ = save_window_position(app_handle, fixed_x, fixed_y).await;
                                });
                            }
                            // 检测窗口关闭请求事件 - 最小化到托盘而不是退出
                            tauri::WindowEvent::CloseRequested { api, .. } => {
                                // 检查是否正在退出
                                if APP_IS_EXITING.load(Ordering::SeqCst) {
                                    // 正在退出,允许关闭
                                    log::info!("应用正在退出,允许窗口关闭");
                                    return;
                                }
                                
                                // 阻止默认的关闭行为
                                api.prevent_close();
                                
                                // 在隐藏前保存当前位置
                                if let Ok(current_position) = win_handle.outer_position() {
                                    let app_handle = app_handle_for_events.clone();
                                    tauri::async_runtime::spawn(async move {
                                        let _ = save_window_position(app_handle, current_position.x, current_position.y).await;
                                    });
                                }
                                
                                // 隐藏窗口到托盘
                                let _ = win_handle.hide();
                            }
                            // 检测窗口销毁事件 - 确保所有窗口关闭后退出进程
                            tauri::WindowEvent::Destroyed => {
                                log::info!("窗口已销毁,检查是否还有其他窗口");
                                let app = app_handle_for_events.clone();
                                
                                // 检查是否还有其他窗口
                                let windows = app.webview_windows();
                                if windows.is_empty() {
                                    log::info!("所有窗口已关闭,准备退出应用");
                                    
                                    // 设置退出标志
                                    APP_IS_EXITING.store(true, Ordering::SeqCst);
                                    
                                    // 停止所有后台线程
                                    NOTIFICATION_THREAD_RUNNING.store(false, Ordering::SeqCst);
                                    WIND_RESTORE_THREAD_RUNNING.store(false, Ordering::SeqCst);
                                    
                                    // 异步调用退出
                                    tauri::async_runtime::spawn(async move {
                                        std::thread::sleep(std::time::Duration::from_millis(100));
                                        std::process::exit(0);
                                    });
                                }
                            }
                            // 其他事件
                            _ => {}
                        }
                    });

                    // 定时器：只处理 Win+D 恢复
                    // 使用 tauri::async_runtime::spawn 代替 std::thread::spawn
                    // 避免从非事件循环线程直接调用 window.show() 导致
                    // 与 tao 事件循环的 WM_PAINT 处理竞争（flush_paint_messages 断言失败）
                    let win_handle2 = window.clone();
                    tauri::async_runtime::spawn(async move {
                        while WIND_RESTORE_THREAD_RUNNING.load(Ordering::SeqCst) {
                            tokio::time::sleep(std::time::Duration::from_millis(300)).await;

                            // 检查退出标志
                            if !WIND_RESTORE_THREAD_RUNNING.load(Ordering::SeqCst) {
                                break;
                            }

                            // 检查窗口是否还存在
                            if win_handle2.is_visible().is_err() {
                                // 窗口可能已关闭，退出循环
                                break;
                            }

                            // 检查Win+D状态
                            if WIN_D_PRESSED.load(Ordering::SeqCst) {
                                // 检查窗口是否可见
                                match win_handle2.is_visible() {
                                    Ok(visible) => {
                                        if !visible {
                                            // 窗口不可见，尝试恢复，但不强制获取焦点
                                            let _ = win_handle2.show();
                                            // 恢复后重置标志
                                            WIN_D_PRESSED.store(false, Ordering::SeqCst);
                                        } else {
                                            // 窗口已经可见，重置标志
                                            WIN_D_PRESSED.store(false, Ordering::SeqCst);
                                        }
                                    }
                                    Err(_) => {
                                        // 窗口可能已关闭，重置标志
                                        WIN_D_PRESSED.store(false, Ordering::SeqCst);
                                    }
                                }
                            }
                        }
                        log::info!("Win+D恢复线程已退出");
                    });
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}