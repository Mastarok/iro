// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use tauri::{command, Window, Emitter};
use iro_core::ProgressCallback;

#[derive(Clone, serde::Serialize)]
struct ProgressPayload {
    current: u64,
    total: u64,
    message: String,
}

struct TauriProgress {
    window: Window,
}

impl ProgressCallback for TauriProgress {
    fn on_progress(&self, current: u64, total: u64, message: String) {
        let _ = self.window.emit("progress", ProgressPayload {
            current,
            total,
            message,
        });
    }
}

#[command]
async fn compress(window: Window, files: Vec<String>, password: String, level: String, output_path: String) -> Result<(), String> {
    println!("Compressing {} files...", files.len());
    let sources: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    
    if sources.is_empty() {
        return Err("No files selected".to_string());
    }
    
    let output_path = PathBuf::from(output_path);

    if output_path.to_string_lossy().contains("src-tauri") {
        println!("WARNING: Writing to src-tauri might trigger a dev server restart!");
    }

    let compression_level = match level.as_str() {
        "store" => 1,
        "fast" => 3,
        "normal" => 10,
        "best" => 21,
        _ => 3,
    };

    let password = password.clone();
    let sources = sources.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let progress = TauriProgress { window };
        iro_core::archiver::pack(&sources, &output_path, &password, compression_level, Some(&progress))
    }).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;

    Ok(())
}

#[command]
async fn extract(window: Window, archive_path: String, password: String, output_dir: String) -> Result<(), String> {
    println!("Extracting {}...", archive_path);
    let input = PathBuf::from(archive_path);
    let output_dir = PathBuf::from(output_dir);

    if !output_dir.exists() {
        std::fs::create_dir_all(&output_dir).map_err(|e| e.to_string())?;
    }

    if output_dir.to_string_lossy().contains("src-tauri") {
        println!("WARNING: Writing to src-tauri might trigger a dev server restart!");
    }

    let password = password.clone();
    let input = input.clone();
    let output_dir = output_dir.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let progress = TauriProgress { window };
        iro_core::archiver::unpack(&input, &output_dir, &password, Some(&progress))
    }).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;

    Ok(())
}


fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![compress, extract])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
