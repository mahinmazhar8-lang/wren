//! Thin shell: connects the interface to wren-core, and on Android to a few system features.
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::{Emitter, Manager, State};
use wren_core::App;

#[tauri::command]
async fn core(app: State<'_, Arc<App>>, cmd: String, args: Value) -> Result<Value, String> {
    let app = app.inner().clone();
    // disk and network work must not hold up the interface
    tauri::async_runtime::spawn_blocking(move || app.call(&cmd, &args)).await.map_err(|e| e.to_string())?
}

/// The Android side, kept so Rust can ask the phone's voice to record a line for a video.
#[cfg(target_os = "android")]
struct Phone<R: tauri::Runtime>(tauri::plugin::PluginHandle<R>);

/// Saving to the gallery, sharing, bar colours and keeping the screen on (see WrenPlugin.kt).
fn android_plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("wren")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                let handle = _api.register_android_plugin("app.wren.mobile", "WrenPlugin")?;
                _app.manage(Phone(handle));
            }
            Ok(())
        })
        .build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(android_plugin())
        .setup(|app| {
            let handle = app.handle().clone();
            let dir = app.path().app_data_dir()?;
            // On Android the starter model is unpacked by WrenPlugin.kt; elsewhere it is a normal file in the app.
            let starter = if cfg!(target_os = "android") { None } else { app.path().resource_dir().ok().map(|d| d.join("starter.gguf")).filter(|p| p.exists()) };
            let core = App::new(&dir, starter, Arc::new(move |event, payload| {
                // keeps the phone from pausing a video that is being made (see FilmService.kt)
                #[cfg(target_os = "android")]
                if event == "film" {
                    let (phone, p) = (handle.clone(), payload.clone());
                    std::thread::spawn(move || phone.state::<Phone<tauri::Wry>>().0.run_mobile_plugin::<Value>("film", p).ok());
                }
                let _ = handle.emit("wren", json!({"event": event, "payload": payload}));
            }))?;
            #[cfg(target_os = "android")]
            {
                let phone = app.handle().clone();
                core.set_voice(Arc::new(move |line, out| {
                    phone
                        .state::<Phone<tauri::Wry>>()
                        .0
                        .run_mobile_plugin::<Value>("recordLine", json!({"text": line.text, "pitch": line.pitch, "rate": line.rate, "path": out}))
                        .is_ok_and(|v| v["ok"] == true)
                }));
            }
            app.manage(core);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![core])
        .run(tauri::generate_context!())
        .expect("Wren could not start");
}
