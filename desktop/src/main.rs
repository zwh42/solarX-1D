//! Same binary, two entry points. Only the child accepts a validated device on stdin.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
    sync::Mutex,
};

#[derive(Default)]
struct Job(Mutex<Option<Child>>);

#[tauri::command]
fn cancel(job: tauri::State<'_, Job>) -> Result<(), String> {
    if let Some(child) = job.0.lock().map_err(|e| e.to_string())?.as_mut() {
        child.kill().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn calculate(
    job: tauri::State<'_, Job>,
    input: String,
    operation: String,
    index: usize,
) -> Result<String, String> {
    if input.len() > 1048576 || !matches!(operation.as_str(), "run" | "check" | "eqe") {
        return Err("Invalid job".into());
    }
    let (stdin, stdout, stderr) = {
        let mut guard = job.0.lock().map_err(|e| e.to_string())?;
        if guard.is_some() {
            return Err("Solver is busy".into());
        }
        let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
            .args(["--worker", &operation, &index.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let pipes = (
            child.stdin.take().unwrap(),
            child.stdout.take().unwrap(),
            child.stderr.take().unwrap(),
        );
        *guard = Some(child);
        pipes
    };
    let result =
        tauri::async_runtime::spawn_blocking(move || -> std::io::Result<(String, String)> {
            let mut stdin = stdin;
            stdin.write_all(input.as_bytes())?;
            drop(stdin);
            let err = std::thread::spawn(move || {
                let mut text = String::new();
                stderr.take(1048576).read_to_string(&mut text).map(|_| text)
            });
            let mut text = String::new();
            stdout.take(64 * 1024 * 1024).read_to_string(&mut text)?;
            Ok((
                text,
                err.join()
                    .map_err(|_| std::io::Error::other("stderr unavailable"))??,
            ))
        })
        .await;
    let mut child = job
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .take()
        .ok_or("Missing worker")?;
    if !matches!(result, Ok(Ok(_))) {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let (data, err) = result
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(data)
    } else if err.is_empty() {
        Err("Cancelled".into())
    } else {
        Err(err)
    }
}

fn worker() -> Result<(), String> {
    let mut input = String::new();
    std::io::stdin()
        .take(1048577)
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())?;
    let d = solarx::Device::parse(&input)?;
    let index = std::env::args()
        .nth(3)
        .and_then(|v| v.parse().ok())
        .ok_or("invalid index")?;
    let json = match std::env::args().nth(2).as_deref() {
        Some("check") => serde_json::to_string(&d),
        Some("eqe") => serde_json::to_string(&solarx::eqe(&d, 1.)?),
        Some("run") => serde_json::to_string(&solarx::simulate(&d, index)?),
        _ => return Err("invalid operation".into()),
    }
    .map_err(|e| e.to_string())?;
    println!("{json}");
    Ok(())
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--worker") {
        if let Err(e) = worker() {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    tauri::Builder::default()
        .manage(Job::default())
        .invoke_handler(tauri::generate_handler![calculate, cancel])
        .on_window_event(|w, e| {
            if matches!(e, tauri::WindowEvent::Destroyed) {
                use tauri::Manager;
                let _ = cancel(w.state::<Job>());
            }
        })
        .run(tauri::generate_context!())
        .expect("desktop runtime");
}
