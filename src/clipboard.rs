use std::process::{Command, Stdio};
use std::io::{Read, Write};
use std::fs;
use std::path::PathBuf;
use crate::history::History;

/// Resimler için geçici dizin
fn images_dir() -> PathBuf {
    let dir = PathBuf::from("/tmp/panox-images");
    fs::create_dir_all(&dir).ok();
    dir
}

/// Clipboard'daki MIME tiplerini al
fn get_mime_types() -> Vec<String> {
    let output = Command::new("wl-paste")
        .args(["--list-types"])
        .output()
        .ok();

    if let Some(out) = output {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|s| s.to_string())
                .collect();
        }
    }
    vec![]
}

/// Resim uzantısı mı kontrol et
fn is_image_file(path: &str) -> bool {
    let lower = path.to_lowercase();
    lower.ends_with(".png") || lower.ends_with(".jpg") ||
    lower.ends_with(".jpeg") || lower.ends_with(".gif") ||
    lower.ends_with(".webp") || lower.ends_with(".bmp") ||
    lower.ends_with(".svg")
}

/// URL decode (basit)
fn urlencoding_decode(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                result.push(byte as char);
            }
        } else {
            result.push(c);
        }
    }
    result
}

/// Clipboard içeriğini al
fn check_clipboard_content() -> (String, String) {
    let types = get_mime_types();

    // 1. Doğrudan image/* varsa (screenshot, image editor vs.)
    for t in &types {
        if t.starts_with("image/") && !t.contains("xml") {
            if let Some(path) = save_image_data(t) {
                return (path, "image".to_string());
            }
        }
    }

    // 2. Dosya kopyalandıysa (text/uri-list var)
    if types.iter().any(|t| t == "text/uri-list") {
        let output = Command::new("wl-paste")
            .args(["-t", "text/uri-list"])
            .output()
            .ok();

        if let Some(out) = output {
            if out.status.success() {
                let uri = String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();

                if uri.starts_with("file://") {
                    let path = urlencoding_decode(&uri[7..]).trim().to_string();

                    if is_image_file(&path) && std::path::Path::new(&path).exists() {
                        // Resim dosyası
                        return (path, "image".to_string());
                    }
                    // Resim olmayan dosya - kaydetme
                    return (String::new(), "text".to_string());
                }
            }
        }
    }

    // 3. Normal text
    let output = Command::new("wl-paste")
        .args(["--no-newline"])
        .output()
        .ok();

    if let Some(out) = output {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !text.is_empty() {
                return (text, "text".to_string());
            }
        }
    }

    (String::new(), "text".to_string())
}

/// Resim verisini kaydet ve path döndür
fn save_image_data(mime_type: &str) -> Option<String> {
    let output = Command::new("wl-paste")
        .args(["-t", mime_type])
        .output()
        .ok()?;

    if !output.status.success() || output.stdout.is_empty() {
        return None;
    }

    // Hash oluştur
    let hash: u64 = output.stdout.iter().take(1000).map(|&b| b as u64).sum();
    let ext = mime_type.split('/').last().unwrap_or("png");
    let filename = format!("{}.{}", hash, ext);
    let path = images_dir().join(&filename);

    if path.exists() {
        return Some(path.to_string_lossy().to_string());
    }

    fs::write(&path, &output.stdout).ok()?;
    Some(path.to_string_lossy().to_string())
}

/// Daemon modunda çalıştır
pub fn run_daemon() {
    println!("panox daemon başlatılıyor...");

    let mut last_content = String::new();

    // Başlangıçta mevcut clipboard içeriğini al (tekrar eklememek için)
    let (initial, _) = check_clipboard_content();
    if !initial.is_empty() {
        last_content = initial;
    }

    let mut child = Command::new("wl-paste")
        .args(["--watch", "echo", "CHANGED"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("wl-paste başlatılamadı. wl-clipboard yüklü mü?");

    let mut stdout = child.stdout.take().unwrap();
    let mut buffer = [0u8; 256];

    loop {
        match stdout.read(&mut buffer) {
            Ok(0) => break,
            Ok(_) => {
                let (content, content_type) = check_clipboard_content();

                if !content.is_empty() && content != last_content {
                    last_content = content.clone();

                    // History'ye ekle (zaten varsa eklemez)
                    History::add_daily(content.clone(), content_type.clone());

                    if content_type == "image" {
                        println!("Yeni resim: {}", content);
                    } else {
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

/// Clipboard'a kopyala (text)
pub fn copy(content: &str) {
    let mut child = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .spawn()
        .expect("wl-copy başlatılamadı");

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
    }

    let _ = child.wait();
}

/// Clipboard'a resim kopyala
pub fn copy_image(path: &str) {
    let mime = if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
        "image/jpeg"
    } else if path.ends_with(".gif") {
        "image/gif"
    } else if path.ends_with(".webp") {
        "image/webp"
    } else {
        "image/png"
    };

    let _ = Command::new("wl-copy")
        .args(["-t", mime])
        .stdin(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            if let Some(mut stdin) = child.stdin.take() {
                if let Ok(data) = fs::read(path) {
                    let _ = stdin.write_all(&data);
                }
            }
            child.wait()
        });
}
