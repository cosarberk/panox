use std::process::{Command, Stdio};
use std::io::Read;
use crate::history::History;

/// Daemon modunda çalıştır - clipboard değişikliklerini dinle
pub fn run_daemon() {
    println!("panox daemon başlatılıyor...");

    let mut last_content = String::new();

    // wl-paste --watch ile her değişiklikte tetiklenir
    let mut child = Command::new("wl-paste")
        .args(["--watch", "cat"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("wl-paste başlatılamadı. wl-clipboard yüklü mü?");

    let mut stdout = child.stdout.take().unwrap();
    let mut buffer = [0u8; 65536]; // 64KB buffer

    loop {
        // Yeni içeriği oku
        match stdout.read(&mut buffer) {
            Ok(0) => break, // EOF
            Ok(n) => {
                if let Ok(content) = String::from_utf8(buffer[..n].to_vec()) {
                    let content = content.trim().to_string();

                    if !content.is_empty() && content != last_content {
                        last_content = content.clone();

                        // RAM'e ekle (günlük)
                        History::add_daily(content.clone(), "text".to_string());

                        println!("Yeni içerik: {}...",
                            content.chars().take(50).collect::<String>());
                    }
                }
            }
            Err(e) => {
                eprintln!("Okuma hatası: {}", e);
                break;
            }
        }
    }
}

/// Mevcut clipboard içeriğini al
pub fn get_current() -> Option<String> {
    let output = Command::new("wl-paste")
        .output()
        .ok()?;

    if output.status.success() {
        String::from_utf8(output.stdout).ok()
    } else {
        None
    }
}

/// Clipboard'a kopyala
pub fn copy(content: &str) {
    let mut child = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .spawn()
        .expect("wl-copy başlatılamadı");

    use std::io::Write;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
    }

    let _ = child.wait();
}
