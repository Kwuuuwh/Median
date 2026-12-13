use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let trimmed = text.trim().to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn format_built_at(seconds: i64) -> String {
    let (y, m, d) = civil_from_days(seconds.div_euclid(86_400));
    let seconds_of_day = seconds.rem_euclid(86_400);
    let (h, min) = (seconds_of_day / 3600, seconds_of_day % 3600 / 60);
    format!("{d:02}.{m:02}.{y}, {h:02}:{min:02}")
}

fn main() {
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/refs");

    let r = git(&["rev-list", "--count", "HEAD"])
        .and_then(|count| count.parse::<u32>().ok())
        .unwrap_or(0);
    let mut commit = git(&["rev-parse", "--short=9", "HEAD"]).unwrap_or_else(|| "unknown".into());
    if git(&["status", "--porcelain"]).is_some() {
        commit.push_str("-dirty");
    }

    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0);

    println!("cargo:rustc-env=MEDIAN_BUILD_R={r}");
    println!("cargo:rustc-env=MEDIAN_BUILD_COMMIT={commit}");
    println!(
        "cargo:rustc-env=MEDIAN_BUILD_AT={}",
        format_built_at(seconds)
    );
    println!(
        "cargo:rustc-env=MEDIAN_UPDATE_PUBKEY={}",
        std::env::var("MEDIAN_UPDATE_PUBKEY").unwrap_or_default()
    );
}
