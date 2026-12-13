use median_tauri::commands;

fn main() {
    let builder = commands::specta_builder();
    builder
        .export(
            specta_typescript::Typescript::default(),
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../apps/window/src/shared/ipc/bindings.ts"
            ),
        )
        .expect("failed to export bindings");
    println!("bindings exported");
}
