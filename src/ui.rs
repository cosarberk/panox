use gtk4::prelude::*;
use gtk4::{self as gtk, Align, Orientation, ScrolledWindow};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use crate::clipboard;
use crate::config::Config;
use crate::history::{History, ClipboardItem};
use crate::i18n::tr;
use crate::settings;

pub fn apply_css(opacity: f64, corner_radius: u32, card_width: u32, position: &str) {
    let (animation_name, transform_from) = match position {
        "top" => ("slide-from-top", "translateY(-100%)"),
        "left" => ("slide-from-left", "translateX(-100%)"),
        "right" => ("slide-from-right", "translateX(100%)"),
        _ => ("slide-from-bottom", "translateY(100%)"),
    };

    let css = format!(
        r#"
        @keyframes {animation_name} {{
            from {{
                transform: {transform_from};
                opacity: 0;
            }}
            to {{
                transform: translate(0, 0);
                opacity: 1;
            }}
        }}

        window, .background {{
            background-color: alpha(@window_bg_color, {opacity});
            border-radius: {corner_radius}px;
            animation: {animation_name} 0.2s ease-out;
        }}

        .card {{
            background-color: @card_bg_color;
            border-radius: {card_radius}px;
            padding: 12px;
            min-width: {card_width}px;
        }}

        .card:hover {{
            background-color: @headerbar_bg_color;
        }}

        .card-pinned {{
            border: 2px solid @accent_bg_color;
        }}

        .card-content {{
            font-size: 13px;
            color: @window_fg_color;
        }}

        .card-time {{
            font-size: 11px;
            color: alpha(@window_fg_color, 0.7);
        }}

        .tab-bar {{
            background-color: alpha(@window_bg_color, 0.5);
            border-radius: 8px;
            padding: 4px;
        }}

        .tab-btn {{
            padding: 6px 12px;
            border-radius: 6px;
            background: transparent;
            font-size: 12px;
        }}

        .tab-btn:checked {{
            background-color: @accent_bg_color;
            color: @accent_fg_color;
        }}
        "#,
        animation_name = animation_name,
        transform_from = transform_from,
        opacity = opacity,
        corner_radius = corner_radius,
        card_radius = corner_radius.saturating_sub(4).max(4),
        card_width = card_width,
    );

    let provider = gtk::CssProvider::new();
    provider.load_from_data(&css);

    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().unwrap(),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_USER,
    );
}

pub fn build_ui(app: &adw::Application) {
    let config = Config::load();
    let position = config.appearance.position.as_str();

    let style_manager = adw::StyleManager::default();
    let color_scheme = match config.appearance.theme.as_str() {
        "dark" => adw::ColorScheme::ForceDark,
        "light" => adw::ColorScheme::ForceLight,
        _ => adw::ColorScheme::PreferDark,
    };
    style_manager.set_color_scheme(color_scheme);

    apply_css(
        config.appearance.opacity,
        config.appearance.corner_radius,
        config.appearance.card_width,
        position,
    );

    let (width, height) = match position {
        "left" | "right" => (300, 600),
        _ => (800, 280),
    };

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .default_width(width)
        .default_height(height)
        .build();

    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);

    match position {
        "top" => {
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Top, 20);
            window.set_margin(Edge::Left, 20);
            window.set_margin(Edge::Right, 20);
        }
        "left" => {
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Bottom, true);
            window.set_margin(Edge::Left, 20);
            window.set_margin(Edge::Top, 20);
            window.set_margin(Edge::Bottom, 20);
        }
        "right" => {
            window.set_anchor(Edge::Right, true);
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Bottom, true);
            window.set_margin(Edge::Right, 20);
            window.set_margin(Edge::Top, 20);
            window.set_margin(Edge::Bottom, 20);
        }
        _ => {
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);
            window.set_anchor(Edge::Right, true);
            window.set_margin(Edge::Bottom, 20);
            window.set_margin(Edge::Left, 20);
            window.set_margin(Edge::Right, 20);
        }
    }

    let is_vertical = matches!(position, "left" | "right");
    let cards_orientation = if is_vertical { Orientation::Vertical } else { Orientation::Horizontal };

    let main_box = gtk::Box::new(Orientation::Vertical, 12);
    main_box.set_margin_top(16);
    main_box.set_margin_bottom(16);
    main_box.set_margin_start(16);
    main_box.set_margin_end(16);

    // Tab bar
    let tab_bar = gtk::Box::new(Orientation::Horizontal, 4);
    tab_bar.add_css_class("tab-bar");

    let all_tab = gtk::ToggleButton::with_label(&tr("all"));
    all_tab.add_css_class("tab-btn");
    all_tab.set_active(true);

    let fav_tab = gtk::ToggleButton::with_label(&tr("favorites"));
    fav_tab.add_css_class("tab-btn");
    fav_tab.set_group(Some(&all_tab));

    let daily_tab = gtk::ToggleButton::with_label(&tr("daily"));
    daily_tab.add_css_class("tab-btn");
    daily_tab.set_group(Some(&all_tab));

    tab_bar.append(&all_tab);
    tab_bar.append(&fav_tab);
    tab_bar.append(&daily_tab);

    // Header
    let header = gtk::Box::new(Orientation::Horizontal, 8);

    let title = gtk::Label::new(Some("Panox"));
    title.add_css_class("title-2");
    header.append(&title);

    if !is_vertical {
        header.append(&tab_bar);
    }

    let spacer = gtk::Box::new(Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    header.append(&spacer);

    let settings_btn = gtk::Button::from_icon_name("emblem-system-symbolic");
    settings_btn.set_tooltip_text(Some(&tr("settings")));
    let window_clone = window.clone();
    settings_btn.connect_clicked(move |_| {
        settings::show_settings(&window_clone);
    });
    header.append(&settings_btn);

    // Stack'i RefCell içinde tut (yenileme için)
    let stack = Rc::new(RefCell::new(gtk::Stack::new()));
    {
        let s = stack.borrow();
        s.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
        s.set_transition_duration(200);
    }

    // Refresh fonksiyonu
    let refresh_stack = {
        let stack = stack.clone();
        let window = window.clone();
        Rc::new(move || {
            let s = stack.borrow();

            // Eski child'ları kaldır
            while let Some(child) = s.first_child() {
                s.remove(&child);
            }

            let history = History::load();

            // Tümü
            let all_scrolled = create_cards_view_with_refresh(
                &history.items, &window, is_vertical, cards_orientation, stack.clone()
            );
            s.add_named(&all_scrolled, Some("all"));

            // Favoriler
            let favorites: Vec<_> = history.items.iter().filter(|i| i.pinned).cloned().collect();
            let fav_scrolled = create_cards_view_with_refresh(
                &favorites, &window, is_vertical, cards_orientation, stack.clone()
            );
            s.add_named(&fav_scrolled, Some("favorites"));

            // Günlük
            let daily: Vec<_> = history.items.iter().filter(|i| !i.pinned).cloned().collect();
            let daily_scrolled = create_cards_view_with_refresh(
                &daily, &window, is_vertical, cards_orientation, stack.clone()
            );
            s.add_named(&daily_scrolled, Some("daily"));
        })
    };

    // İlk yükleme
    refresh_stack();

    // Dosya değişikliğini izle (daemon yeni içerik eklediğinde güncelle)
    let daily_path = std::path::PathBuf::from("/tmp/panox-daily.json");
    let file = gtk::gio::File::for_path(&daily_path);
    if let Ok(monitor) = file.monitor_file(gtk::gio::FileMonitorFlags::NONE, gtk::gio::Cancellable::NONE) {
        let refresh_on_change = refresh_stack.clone();
        monitor.connect_changed(move |_, _, _, _| {
            refresh_on_change();
        });
        // Monitor'ü uygulama kapanana kadar canlı tut
        std::mem::forget(monitor);
    }

    // Clear butonu
    let clear_btn = gtk::Button::with_label(&tr("clear"));
    clear_btn.add_css_class("destructive-action");
    let refresh = refresh_stack.clone();
    clear_btn.connect_clicked(move |_| {
        let mut history = History::load();
        history.clear();
        history.save();
        refresh();
    });
    header.append(&clear_btn);

    let close_btn = gtk::Button::with_label(&tr("close"));
    let window_clone = window.clone();
    close_btn.connect_clicked(move |_| {
        window_clone.close();
    });
    header.append(&close_btn);

    main_box.append(&header);

    if is_vertical {
        tab_bar.set_halign(Align::Center);
        main_box.append(&tab_bar);
    }

    // Tab değişimi
    let stack_clone = stack.clone();
    all_tab.connect_toggled(move |btn| {
        if btn.is_active() {
            stack_clone.borrow().set_visible_child_name("all");
        }
    });

    let stack_clone = stack.clone();
    fav_tab.connect_toggled(move |btn| {
        if btn.is_active() {
            stack_clone.borrow().set_visible_child_name("favorites");
        }
    });

    let stack_clone = stack.clone();
    daily_tab.connect_toggled(move |btn| {
        if btn.is_active() {
            stack_clone.borrow().set_visible_child_name("daily");
        }
    });

    main_box.append(&*stack.borrow());
    window.set_content(Some(&main_box));

    // ESC ile kapat
    let controller = gtk::EventControllerKey::new();
    let window_clone = window.clone();
    controller.connect_key_pressed(move |_, key, _, _| {
        if key == gtk::gdk::Key::Escape {
            window_clone.close();
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
    window.add_controller(controller);

    window.present();
}

fn create_cards_view_with_refresh(
    items: &[ClipboardItem],
    window: &adw::ApplicationWindow,
    is_vertical: bool,
    orientation: Orientation,
    stack: Rc<RefCell<gtk::Stack>>,
) -> ScrolledWindow {
    let scrolled = ScrolledWindow::builder()
        .hscrollbar_policy(if is_vertical { gtk::PolicyType::Never } else { gtk::PolicyType::Automatic })
        .vscrollbar_policy(if is_vertical { gtk::PolicyType::Automatic } else { gtk::PolicyType::Never })
        .hexpand(true)
        .vexpand(true)
        .build();

    let cards_box = gtk::Box::new(orientation, 12);
    if is_vertical {
        cards_box.set_halign(Align::Fill);
    } else {
        cards_box.set_valign(Align::Center);
    }

    if items.is_empty() {
        let empty_label = gtk::Label::new(Some(&tr("empty")));
        empty_label.add_css_class("dim-label");
        cards_box.append(&empty_label);
    } else {
        for item in items.iter().take(50) {
            let card = create_card_with_refresh(item, window, stack.clone(), is_vertical, orientation);
            cards_box.append(&card);
        }
    }

    scrolled.set_child(Some(&cards_box));
    scrolled
}

fn create_card_with_refresh(
    item: &ClipboardItem,
    window: &adw::ApplicationWindow,
    stack: Rc<RefCell<gtk::Stack>>,
    is_vertical: bool,
    orientation: Orientation,
) -> gtk::Box {
    let card = gtk::Box::new(Orientation::Vertical, 8);
    card.add_css_class("card");

    if item.pinned {
        card.add_css_class("card-pinned");
    }

    let is_image = item.content_type == "image";

    if is_image {
        // Resim göster
        let picture = gtk::Picture::for_filename(&item.content);
        picture.set_can_shrink(true);
        picture.set_size_request(120, 80);
        card.append(&picture);
    } else {
        // Text göster
        let preview: String = item.content.chars().take(100).collect();
        let preview = if item.content.len() > 100 {
            format!("{}...", preview)
        } else {
            preview
        };

        let content_label = gtk::Label::new(Some(&preview));
        content_label.set_wrap(true);
        content_label.set_xalign(0.0);
        content_label.set_max_width_chars(30);
        content_label.add_css_class("card-content");
        card.append(&content_label);
    }

    let time_str = item.timestamp.format("%H:%M").to_string();
    let time_label = gtk::Label::new(Some(&time_str));
    time_label.set_xalign(0.0);
    time_label.add_css_class("card-time");
    card.append(&time_label);

    let buttons = gtk::Box::new(Orientation::Horizontal, 4);
    buttons.set_halign(Align::End);

    // Favori butonu
    let fav_icon = if item.pinned { "starred-symbolic" } else { "non-starred-symbolic" };
    let fav_btn = gtk::Button::from_icon_name(fav_icon);
    fav_btn.set_tooltip_text(Some(&tr("favorite")));
    let item_id = item.id;
    let stack_clone = stack.clone();
    let window_clone = window.clone();
    fav_btn.connect_clicked(move |_| {
        let mut history = History::load();
        history.toggle_pin(item_id);
        history.save();
        // Stack'i yenile
        refresh_stack_content(&stack_clone, &window_clone, is_vertical, orientation);
    });
    buttons.append(&fav_btn);

    // Sil butonu
    let del_btn = gtk::Button::from_icon_name("user-trash-symbolic");
    del_btn.add_css_class("destructive-action");
    del_btn.set_tooltip_text(Some(&tr("delete")));
    let item_id = item.id;
    let stack_clone = stack.clone();
    let window_clone = window.clone();
    del_btn.connect_clicked(move |_| {
        let mut history = History::load();
        history.remove(item_id);
        history.save();
        // Stack'i yenile
        refresh_stack_content(&stack_clone, &window_clone, is_vertical, orientation);
    });
    buttons.append(&del_btn);

    card.append(&buttons);

    // Tıklayınca kopyala ve kapat
    let gesture = gtk::GestureClick::new();
    let content = item.content.clone();
    let content_type = item.content_type.clone();
    let window_clone = window.clone();
    gesture.connect_released(move |_, _, _, _| {
        if content_type == "image" {
            clipboard::copy_image(&content);
        } else {
            clipboard::copy(&content);
        }
        window_clone.close();
    });
    card.add_controller(gesture);

    card
}

fn refresh_stack_content(
    stack: &Rc<RefCell<gtk::Stack>>,
    window: &adw::ApplicationWindow,
    is_vertical: bool,
    orientation: Orientation,
) {
    let s = stack.borrow();
    let current = s.visible_child_name().map(|s| s.to_string());

    // Eski child'ları kaldır
    while let Some(child) = s.first_child() {
        s.remove(&child);
    }

    let history = History::load();

    // Tümü
    let all_scrolled = create_cards_view_with_refresh(
        &history.items, window, is_vertical, orientation, stack.clone()
    );
    s.add_named(&all_scrolled, Some("all"));

    // Favoriler
    let favorites: Vec<_> = history.items.iter().filter(|i| i.pinned).cloned().collect();
    let fav_scrolled = create_cards_view_with_refresh(
        &favorites, window, is_vertical, orientation, stack.clone()
    );
    s.add_named(&fav_scrolled, Some("favorites"));

    // Günlük
    let daily: Vec<_> = history.items.iter().filter(|i| !i.pinned).cloned().collect();
    let daily_scrolled = create_cards_view_with_refresh(
        &daily, window, is_vertical, orientation, stack.clone()
    );
    s.add_named(&daily_scrolled, Some("daily"));

    // Önceki tab'a geri dön
    if let Some(name) = current {
        s.set_visible_child_name(&name);
    }
}
