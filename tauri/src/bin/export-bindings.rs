use median_tauri::commands;
use specta_typescript::{BigIntExportBehavior, Typescript};

fn main() {
    let builder = commands::specta_builder();
    builder
        .export(
            // artifact sizes stay below 2^53, safe as a TS number
            Typescript::default().bigint(BigIntExportBehavior::Number),
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../apps/window/src/shared/ipc/bindings.ts"
            ),
        )
        .expect("failed to export bindings");
    println!("bindings exported");
}
