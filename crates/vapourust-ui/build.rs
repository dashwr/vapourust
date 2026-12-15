use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    let output = if let Ok(epoch) = std::env::var("SOURCE_DATE_EPOCH") {
        Command::new("date")
            .args(["-u", "-d", &format!("@{epoch}"), "+%d/%m/%y"])
            .output()
    } else {
        Command::new("date").arg("+%d/%m/%y").output()
    };

    let build_date = output
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "15/12/26".to_string());

    println!("cargo:rustc-env=VAPOURUST_BUILD_DATE={build_date}");
}
