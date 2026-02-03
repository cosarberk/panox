use std::collections::HashMap;
use std::sync::OnceLock;

/// Basit çeviri sistemi
pub struct Translations {
    locale: String,
    strings: HashMap<&'static str, HashMap<&'static str, &'static str>>,
}

impl Translations {
    pub fn new() -> Self {
        let locale = std::env::var("LANG")
            .unwrap_or_else(|_| "en_US".to_string())
            .split('.')
            .next()
            .unwrap_or("en_US")
            .to_string();

        let mut strings: HashMap<&'static str, HashMap<&'static str, &'static str>> = HashMap::new();

        // Türkçe
        let mut tr_tr: HashMap<&'static str, &'static str> = HashMap::new();
        tr_tr.insert("clear", "Temizle");
        tr_tr.insert("close", "Kapat");
        tr_tr.insert("empty", "Pano geçmişi boş");
        tr_tr.insert("pin", "Sabitle");
        tr_tr.insert("delete", "Sil");
        tr_tr.insert("search", "Ara...");
        tr_tr.insert("pinned", "Sabitlenmiş");
        tr_tr.insert("copied", "Kopyalandı");
        tr_tr.insert("settings", "Ayarlar");
        tr_tr.insert("general", "Genel");
        tr_tr.insert("appearance", "Görünüm");
        tr_tr.insert("about", "Hakkında");
        tr_tr.insert("language", "Dil");
        tr_tr.insert("max_history", "Maksimum geçmiş");
        tr_tr.insert("save_images", "Resimleri kaydet");
        tr_tr.insert("theme", "Tema");
        tr_tr.insert("position", "Konum");
        tr_tr.insert("opacity", "Şeffaflık");
        tr_tr.insert("corner_radius", "Köşe yuvarlaklığı");
        tr_tr.insert("card_width", "Kart genişliği");
        tr_tr.insert("version", "Versiyon");
        tr_tr.insert("author", "Geliştirici");
        tr_tr.insert("website", "Web sitesi");
        tr_tr.insert("save", "Kaydet");
        tr_tr.insert("cancel", "İptal");
        tr_tr.insert("all", "Tümü");
        tr_tr.insert("favorites", "Favoriler");
        tr_tr.insert("daily", "Günlük");
        tr_tr.insert("favorite", "Favorilere ekle");
        tr_tr.insert("delete_confirm_title", "Silmek istediğinize emin misiniz?");
        tr_tr.insert("delete_confirm_message", "Bu işlem geri alınamaz.");
        strings.insert("tr_TR", tr_tr);

        // İngilizce (varsayılan)
        let mut en_us: HashMap<&'static str, &'static str> = HashMap::new();
        en_us.insert("clear", "Clear");
        en_us.insert("close", "Close");
        en_us.insert("empty", "Clipboard history is empty");
        en_us.insert("pin", "Pin");
        en_us.insert("delete", "Delete");
        en_us.insert("search", "Search...");
        en_us.insert("pinned", "Pinned");
        en_us.insert("copied", "Copied");
        en_us.insert("settings", "Settings");
        en_us.insert("general", "General");
        en_us.insert("appearance", "Appearance");
        en_us.insert("about", "About");
        en_us.insert("language", "Language");
        en_us.insert("max_history", "Max history");
        en_us.insert("save_images", "Save images");
        en_us.insert("theme", "Theme");
        en_us.insert("position", "Position");
        en_us.insert("opacity", "Opacity");
        en_us.insert("corner_radius", "Corner radius");
        en_us.insert("card_width", "Card width");
        en_us.insert("version", "Version");
        en_us.insert("author", "Author");
        en_us.insert("website", "Website");
        en_us.insert("save", "Save");
        en_us.insert("cancel", "Cancel");
        en_us.insert("all", "All");
        en_us.insert("favorites", "Favorites");
        en_us.insert("daily", "Daily");
        en_us.insert("favorite", "Add to favorites");
        en_us.insert("delete_confirm_title", "Are you sure you want to delete?");
        en_us.insert("delete_confirm_message", "This action cannot be undone.");
        strings.insert("en_US", en_us);

        Self { locale, strings }
    }

    pub fn get(&self, key: &str) -> String {
        // Önce tam locale dene (tr_TR)
        if let Some(translations) = self.strings.get(self.locale.as_str()) {
            if let Some(value) = translations.get(key) {
                return value.to_string();
            }
        }

        // Sonra kısa locale dene (tr)
        let short_locale = self.locale.split('_').next().unwrap_or("en");
        for (loc, translations) in &self.strings {
            if loc.starts_with(short_locale) {
                if let Some(value) = translations.get(key) {
                    return value.to_string();
                }
            }
        }

        // Varsayılan: İngilizce
        if let Some(translations) = self.strings.get("en_US") {
            if let Some(value) = translations.get(key) {
                return value.to_string();
            }
        }

        // Bulunamazsa key'i döndür
        key.to_string()
    }
}

// Global instance
static TRANSLATIONS: OnceLock<Translations> = OnceLock::new();

pub fn tr(key: &str) -> String {
    TRANSLATIONS
        .get_or_init(Translations::new)
        .get(key)
}
