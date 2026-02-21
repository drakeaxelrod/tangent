mod pal;
mod engine;
mod hid;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! Tangent is running.", name)
}

pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tangent");
}
