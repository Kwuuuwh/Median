use median_tauri::commands;
use specta_typescript::{BigIntExportBehavior, Typescript};

fn main() {
    let builder = commands::specta_builder();
    builder
        .export(
            // u64 размеров артефактов всегда < 2^53, number безопасен
            Typescript::default().bigint(BigIntExportBehavior::Number),
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../apps/window/src/shared/ipc/bindings.ts"
            ),
        )
        .expect("failed to export bindings");
    println!("bindings exported");
}
