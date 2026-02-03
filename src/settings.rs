use gtk4::prelude::*;
use gtk4::{self as gtk, Align, Orientation};
use libadwaita as adw;
use libadwaita::prelude::*;
use crate::config::Config;
use crate::i18n::tr;
use crate::ui::apply_css;

pub fn show_settings(parent: &adw::ApplicationWindow) {
    let config = Config::load();

    let dialog = adw::Window::builder()
        .title(&tr("settings"))
        .default_width(500)
        .default_height(600)
        .modal(true)
        .transient_for(parent)
        .build();

    let content = gtk::Box::new(Orientation::Vertical, 0);

    // Başlık çubuğu
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&gtk::Label::new(Some(&tr("settings")))));
    content.append(&header);

    // Ana içerik - kaydırılabilir
    let scrolled = gtk::ScrolledWindow::builder()
        .vexpand(true)
        .build();

    let main_box = gtk::Box::new(Orientation::Vertical, 24);
    main_box.set_margin_top(24);
    main_box.set_margin_bottom(24);
    main_box.set_margin_start(24);
    main_box.set_margin_end(24);

    // === GENEL AYARLAR ===
    let general_group = adw::PreferencesGroup::new();
    general_group.set_title(&tr("general"));

    // Dil seçimi
    let lang_row = adw::ComboRow::new();
    lang_row.set_title(&tr("language"));
    let languages = gtk::StringList::new(&["Sistem", "Türkçe", "English"]);
    lang_row.set_model(Some(&languages));

    let lang_idx = match config.general.language.as_str() {
        "system" => 0,
        "tr_TR" | "tr" => 1,
        "en_US" | "en" => 2,
        _ => 0,
    };
    lang_row.set_selected(lang_idx);
    general_group.add(&lang_row);

    // Maksimum geçmiş
    let history_row = adw::ActionRow::new();
    history_row.set_title(&tr("max_history"));
    let history_spin = gtk::SpinButton::with_range(10.0, 500.0, 10.0);
    history_spin.set_value(config.general.max_history as f64);
    history_spin.set_valign(Align::Center);
    history_row.add_suffix(&history_spin);
    general_group.add(&history_row);

    // Resimleri kaydet
    let images_row = adw::ActionRow::new();
    images_row.set_title(&tr("save_images"));
    let images_switch = gtk::Switch::new();
    images_switch.set_active(config.general.save_images);
    images_switch.set_valign(Align::Center);
    images_row.add_suffix(&images_switch);
    images_row.set_activatable_widget(Some(&images_switch));
    general_group.add(&images_row);

    main_box.append(&general_group);

    // === GÖRÜNÜM ===
    let appearance_group = adw::PreferencesGroup::new();
    appearance_group.set_title(&tr("appearance"));

    // Tema seçimi
    let theme_row = adw::ComboRow::new();
    theme_row.set_title(&tr("theme"));
    let themes = gtk::StringList::new(&["Sistem", "Koyu", "Açık"]);
    theme_row.set_model(Some(&themes));

    let theme_idx = match config.appearance.theme.as_str() {
        "system" => 0,
        "dark" => 1,
        "light" => 2,
        _ => 0,
    };
    theme_row.set_selected(theme_idx);

    // Tema değişince anında uygula
    theme_row.connect_selected_notify(|row| {
        let style_manager = adw::StyleManager::default();
        let color_scheme = match row.selected() {
            1 => adw::ColorScheme::ForceDark,
            2 => adw::ColorScheme::ForceLight,
            _ => adw::ColorScheme::PreferDark,
        };
        style_manager.set_color_scheme(color_scheme);
    });

    appearance_group.add(&theme_row);

    // Pozisyon seçimi
    let position_row = adw::ComboRow::new();
    position_row.set_title(&tr("position"));
    let positions = gtk::StringList::new(&["Alt", "Üst", "Sol", "Sağ"]);
    position_row.set_model(Some(&positions));

    let pos_idx = match config.appearance.position.as_str() {
        "bottom" => 0,
        "top" => 1,
        "left" => 2,
        "right" => 3,
        _ => 0,
    };
    position_row.set_selected(pos_idx);
    appearance_group.add(&position_row);

    // Şeffaflık
    let opacity_row = adw::ActionRow::new();
    opacity_row.set_title(&tr("opacity"));
    let opacity_scale = gtk::Scale::with_range(Orientation::Horizontal, 0.5, 1.0, 0.05);
    opacity_scale.set_value(config.appearance.opacity);
    opacity_scale.set_width_request(150);
    opacity_scale.set_valign(Align::Center);
    opacity_row.add_suffix(&opacity_scale);
    appearance_group.add(&opacity_row);

    // Köşe yuvarlaklığı
    let radius_row = adw::ActionRow::new();
    radius_row.set_title(&tr("corner_radius"));
    let radius_spin = gtk::SpinButton::with_range(0.0, 32.0, 2.0);
    radius_spin.set_value(config.appearance.corner_radius as f64);
    radius_spin.set_valign(Align::Center);
    radius_row.add_suffix(&radius_spin);
    appearance_group.add(&radius_row);

    // Kart genişliği
    let card_width_row = adw::ActionRow::new();
    card_width_row.set_title(&tr("card_width"));
    let card_width_spin = gtk::SpinButton::with_range(150.0, 400.0, 10.0);
    card_width_spin.set_value(config.appearance.card_width as f64);
    card_width_spin.set_valign(Align::Center);
    card_width_row.add_suffix(&card_width_spin);
    appearance_group.add(&card_width_row);

    // Anlık CSS güncelleme için closure'lar
    let opacity_for_css = opacity_scale.clone();
    let radius_for_css = radius_spin.clone();
    let card_width_for_css = card_width_spin.clone();
    let position_for_css = position_row.clone();

    let update_css = move || {
        let pos = match position_for_css.selected() {
            1 => "top",
            2 => "left",
            3 => "right",
            _ => "bottom",
        };
        apply_css(
            opacity_for_css.value(),
            radius_for_css.value() as u32,
            card_width_for_css.value() as u32,
            pos,
        );
    };

    // Şeffaflık değişince
    let update_css_clone = update_css.clone();
    opacity_scale.connect_value_changed(move |_| {
        update_css_clone();
    });

    // Köşe yuvarlaklığı değişince
    let update_css_clone = update_css.clone();
    radius_spin.connect_value_changed(move |_| {
        update_css_clone();
    });

    // Kart genişliği değişince
    let update_css_clone = update_css.clone();
    card_width_spin.connect_value_changed(move |_| {
        update_css_clone();
    });

    // Pozisyon değişince (not: pencere konumu yeniden açılınca değişir)
    let update_css_clone = update_css.clone();
    position_row.connect_selected_notify(move |_| {
        update_css_clone();
    });

    main_box.append(&appearance_group);

    // === HAKKINDA ===
    let about_group = adw::PreferencesGroup::new();
    about_group.set_title(&tr("about"));

    // Versiyon
    let version_row = adw::ActionRow::new();
    version_row.set_title(&tr("version"));
    version_row.set_subtitle(&config.about.version);
    about_group.add(&version_row);

    // Yazar
    let author_row = adw::ActionRow::new();
    author_row.set_title(&tr("author"));
    author_row.set_subtitle(&config.about.author);
    about_group.add(&author_row);

    // Website
    let website_row = adw::ActionRow::new();
    website_row.set_title(&tr("website"));
    website_row.set_subtitle(&config.about.website);
    website_row.set_activatable(true);
    let website = config.about.website.clone();
    website_row.connect_activated(move |_| {
        let _ = open::that(&website);
    });
    about_group.add(&website_row);

    main_box.append(&about_group);

    // Kaydet butonu
    let save_btn = gtk::Button::with_label(&tr("save"));
    save_btn.add_css_class("suggested-action");
    save_btn.set_halign(Align::Center);
    save_btn.set_margin_top(24);

    let dialog_clone = dialog.clone();
    let lang_row_clone = lang_row.clone();
    let theme_row_clone = theme_row.clone();
    let position_row_clone = position_row.clone();
    let history_spin_clone = history_spin.clone();
    let images_switch_clone = images_switch.clone();
    let opacity_scale_clone = opacity_scale.clone();
    let radius_spin_clone = radius_spin.clone();
    let card_width_spin_clone = card_width_spin.clone();

    save_btn.connect_clicked(move |_| {
        let mut config = Config::load();

        // Dil
        config.general.language = match lang_row_clone.selected() {
            0 => "system".to_string(),
            1 => "tr_TR".to_string(),
            2 => "en_US".to_string(),
            _ => "system".to_string(),
        };

        // Tema
        config.appearance.theme = match theme_row_clone.selected() {
            0 => "system".to_string(),
            1 => "dark".to_string(),
            2 => "light".to_string(),
            _ => "system".to_string(),
        };

        // Pozisyon
        config.appearance.position = match position_row_clone.selected() {
            0 => "bottom".to_string(),
            1 => "top".to_string(),
            2 => "left".to_string(),
            3 => "right".to_string(),
            _ => "bottom".to_string(),
        };

        config.general.max_history = history_spin_clone.value() as usize;
        config.general.save_images = images_switch_clone.is_active();
        config.appearance.opacity = opacity_scale_clone.value();
        config.appearance.corner_radius = radius_spin_clone.value() as u32;
        config.appearance.card_width = card_width_spin_clone.value() as u32;

        config.save();
        dialog_clone.close();
    });

    main_box.append(&save_btn);

    scrolled.set_child(Some(&main_box));
    content.append(&scrolled);

    dialog.set_content(Some(&content));
    dialog.present();
}
