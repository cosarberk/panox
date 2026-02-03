use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardItem {
    pub id: u64,
    pub content: String,
    pub content_type: String,
    pub timestamp: DateTime<Utc>,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct StoredItems {
    items: Vec<ClipboardItem>,
    next_id: u64,
}

pub struct History {
    pub items: Vec<ClipboardItem>,
}

impl History {
    /// Favoriler - kalıcı (disk)
    fn favorites_path() -> PathBuf {
        let data_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("panox");
        fs::create_dir_all(&data_dir).ok();
        data_dir.join("favorites.json")
    }

    /// Günlük - geçici (RAM - /tmp tmpfs üzerinde)
    fn daily_path() -> PathBuf {
        PathBuf::from("/tmp/panox-daily.json")
    }

    fn load_file(path: &PathBuf) -> StoredItems {
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(items) = serde_json::from_str(&content) {
                    return items;
                }
            }
        }
        StoredItems::default()
    }

    fn save_file(path: &PathBuf, items: &StoredItems) {
        if let Ok(content) = serde_json::to_string_pretty(items) {
            let _ = fs::write(path, content);
        }
    }

    /// Tüm geçmişi yükle (favoriler + günlük)
    pub fn load() -> Self {
        let mut items = Vec::new();

        // Favorileri yükle (disk)
        let favorites = Self::load_file(&Self::favorites_path());
        items.extend(favorites.items);

        // Günlükleri yükle (RAM - /tmp)
        let daily = Self::load_file(&Self::daily_path());
        items.extend(daily.items);

        // Zamana göre sırala (en yeni önce)
        items.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        Self { items }
    }

    /// Kaydet - favoriler disk'e, günlükler /tmp'ye
    pub fn save(&self) {
        let favorites: Vec<_> = self.items.iter().filter(|i| i.pinned).cloned().collect();
        let daily: Vec<_> = self.items.iter().filter(|i| !i.pinned).cloned().collect();

        // Favorileri disk'e kaydet
        Self::save_file(&Self::favorites_path(), &StoredItems {
            items: favorites,
            next_id: 0,
        });

        // Günlükleri /tmp'ye kaydet (RAM)
        Self::save_file(&Self::daily_path(), &StoredItems {
            items: daily,
            next_id: 0,
        });
    }

    /// Yeni günlük öğe ekle
    pub fn add_daily(content: String, content_type: String) {
        let mut daily = Self::load_file(&Self::daily_path());
        let favorites = Self::load_file(&Self::favorites_path());

        // Aynı içerik varsa ekleme
        if daily.items.iter().any(|i| i.content == content) {
            return;
        }
        if favorites.items.iter().any(|i| i.content == content) {
            return;
        }

        daily.next_id += 1;
        let item = ClipboardItem {
            id: daily.next_id,
            content,
            content_type,
            timestamp: Utc::now(),
            pinned: false,
        };

        daily.items.insert(0, item);

        // Maksimum 100 günlük öğe
        if daily.items.len() > 100 {
            daily.items.truncate(100);
        }

        Self::save_file(&Self::daily_path(), &daily);
    }

    /// Öğeyi sil
    pub fn remove(&mut self, id: u64) {
        self.items.retain(|i| i.id != id);
    }

    /// Öğeyi favorilere ekle/çıkar
    pub fn toggle_pin(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.pinned = !item.pinned;
        }
    }

    /// Günlük öğeleri temizle (favoriler kalır)
    pub fn clear(&mut self) {
        self.items.retain(|i| i.pinned);
        // /tmp'deki günlükleri de temizle
        let _ = fs::remove_file(Self::daily_path());
    }
}
