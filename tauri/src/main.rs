fn main() {
    if let Err(error) = median_tauri::run() {
        eprintln!("median: {error:#}");
        std::process::exit(1);
    }
}
