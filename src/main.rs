mod clipboard;
mod config;
mod history;
mod i18n;
mod settings;
mod ui;

use gtk4::prelude::*;
use libadwaita as adw;
use std::env;

const APP_ID: &str = "io.github.panox";

fn main() {
    let args: Vec<String> = env::args().collect();

    // Daemon modu: --daemon ile çalıştırılırsa arka planda clipboard dinle
    if args.len() > 1 && args[1] == "--daemon" {
        clipboard::run_daemon();
        return;
    }

    // Libadwaita'yı başlat
    adw::init().expect("Libadwaita başlatılamadı");

    // GUI modu: paneli göster
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(ui::build_ui);
    app.run();
}
