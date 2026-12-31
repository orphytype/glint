use rune::login_item::{LoginItemOptions, set_enabled_with};

pub const BACKGROUND: &str = "--background";

pub fn started_at_login() -> bool {
    rune::launched_at_login() || std::env::args().any(|a| a == BACKGROUND)
}

pub fn apply(on: bool) {
    crate::net::spawn(async move {
        let _ = tokio::task::spawn_blocking(move || {
            let opts = LoginItemOptions::new().app_id("Glint").display_name("Glint").arg(BACKGROUND);
            if let Err(e) = set_enabled_with(on, &opts) {
                eprintln!("[autostart] {e}");
            }
        })
        .await;
    });
}
