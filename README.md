# Panox

A modern, visually appealing clipboard manager designed specifically for Wayland compositors. Built with GTK4 and Libadwaita, Panox provides a seamless clipboard experience with support for both text and images.

![Panox Preview](https://raw.githubusercontent.com/cosarberk/panox/main/preview/img1.png)

## Features

- **Modern UI**: Clean, card-based interface with smooth slide-in animations
- **Image Support**: Full support for copying and pasting images from file managers and screenshot tools
- **Dual Storage System**:
  - **Favorites**: Permanently stored on disk (`~/.local/share/panox/`)
  - **Daily Items**: Stored in RAM (`/tmp/`) - automatically cleared on system restart
- **Tab Organization**: Three tabs for easy navigation - All, Favorites, and Daily
- **Real-time Updates**: UI automatically refreshes when new clipboard content is detected
- **Customizable Appearance**:
  - Multiple themes (System, Dark, Light)
  - Adjustable opacity
  - Configurable corner radius
  - Variable card width
  - Position options (Top, Bottom, Left, Right)
- **Internationalization**: Full support for English and Turkish
- **Wayland Native**: Built specifically for wlroots-based compositors (Sway, Hyprland, etc.)
- **Layer Shell Support**: Proper overlay behavior using gtk4-layer-shell

## Installation

### Dependencies

**Runtime Dependencies:**
- GTK4
- Libadwaita
- gtk4-layer-shell
- wl-clipboard

**Build Dependencies:**
- Rust (cargo)
- pkg-config

### Arch Linux (AUR)

```bash
yay -S panox
```

### From Source

```bash
git clone https://github.com/cosarberk/panox.git
cd panox
cargo build --release
sudo make install
```

### Manual Installation

```bash
# Build
cargo build --release

# Install binary
sudo install -Dm755 target/release/panox /usr/local/bin/panox

# Install desktop files
sudo install -Dm644 data/panox.desktop /usr/share/applications/panox.desktop
sudo install -Dm644 data/panox-daemon.desktop /etc/xdg/autostart/panox-daemon.desktop

# Install icon
sudo install -Dm644 data/icons/panox.svg /usr/share/icons/hicolor/scalable/apps/panox.svg

# Install systemd service (optional)
sudo install -Dm644 data/panox-daemon.service /usr/lib/systemd/user/panox-daemon.service
```

## Usage

### Starting the Daemon

The daemon monitors your clipboard and saves copied content. It starts automatically on login if you installed the autostart desktop file.

**Manual start:**
```bash
panox --daemon &
```

**Using systemd:**
```bash
systemctl --user enable --now panox-daemon
```

### Opening the Clipboard Manager

Simply run:
```bash
panox
```

### Recommended: Set a Keyboard Shortcut

**For Sway/i3:**
```
bindsym $mod+v exec panox
```

**For Hyprland:**
```
bind = SUPER, V, exec, panox
```

### Keyboard Controls

- **ESC**: Close the clipboard manager
- **Click on card**: Copy content to clipboard and close
- **Star button**: Toggle favorite status
- **Trash button**: Delete item

## Configuration

Configuration is stored in `~/.config/panox/config.toml`:

```toml
[general]
max_history = 100
save_images = true
language = "en_US"  # or "tr_TR"

[appearance]
theme = "system"    # "system", "dark", "light"
position = "bottom" # "top", "bottom", "left", "right"
opacity = 0.95
corner_radius = 16
card_width = 200
```

## How It Works

### Architecture

Panox consists of two components:

1. **Daemon** (`panox --daemon`): Runs in the background and monitors clipboard changes using `wl-paste --watch`. When new content is copied:
   - Text content is saved directly
   - Image files (copied from file managers) are detected via `text/uri-list` MIME type
   - Direct image data (from screenshots/editors) is saved to `/tmp/panox-images/`

2. **GUI** (`panox`): The clipboard manager interface that:
   - Displays clipboard history as visual cards
   - Watches the history file for real-time updates
   - Allows quick pasting by clicking on items
   - Provides favorite/delete functionality

### Storage

- **Favorites** (`~/.local/share/panox/favorites.json`): Persistent storage for pinned items
- **Daily** (`/tmp/panox-daily.json`): Temporary storage cleared on reboot
- **Images** (`/tmp/panox-images/`): Cached image data

## Troubleshooting

### Clipboard not being captured

1. Make sure the daemon is running:
   ```bash
   pgrep -f "panox.*daemon"
   ```

2. Check if wl-clipboard is installed:
   ```bash
   which wl-paste wl-copy
   ```

3. Run the daemon in foreground to see debug output:
   ```bash
   panox --daemon 2>&1
   ```

### Images not showing

1. Verify the image was detected as an image type:
   ```bash
   cat /tmp/panox-daily.json | grep content_type
   ```

2. Check clipboard MIME types after copying an image:
   ```bash
   wl-paste --list-types
   ```

### UI not updating in real-time

The UI watches `/tmp/panox-daily.json` for changes. Make sure:
1. The daemon is running
2. The file exists and is being updated

## Uninstallation

```bash
sudo make uninstall
```

Or manually:
```bash
sudo rm /usr/local/bin/panox
sudo rm /usr/share/applications/panox.desktop
sudo rm /etc/xdg/autostart/panox-daemon.desktop
sudo rm /usr/share/icons/hicolor/scalable/apps/panox.svg
sudo rm /usr/lib/systemd/user/panox-daemon.service
rm -rf ~/.config/panox
rm -rf ~/.local/share/panox
```

## For Developers

### Project Structure

```
panox/
├── src/
│   ├── main.rs         # Entry point, CLI argument handling
│   ├── ui.rs           # GTK4/Libadwaita UI implementation
│   ├── clipboard.rs    # Clipboard monitoring and copying
│   ├── history.rs      # History storage and management
│   ├── config.rs       # Configuration file handling
│   ├── settings.rs     # Settings dialog
│   └── i18n.rs         # Internationalization
├── data/
│   ├── panox.desktop           # Application launcher
│   ├── panox-daemon.desktop    # Autostart entry
│   ├── panox-daemon.service    # Systemd user service
│   └── icons/
│       └── panox.svg           # Application icon
├── debian/             # Debian packaging files
├── preview/            # Preview images
├── Cargo.toml          # Rust dependencies
├── PKGBUILD           # Arch Linux packaging
├── Makefile           # Installation targets
└── LICENSE            # MIT License
```

### Building for Development

```bash
# Debug build
cargo build

# Run daemon
./target/debug/panox --daemon &

# Run GUI
./target/debug/panox

# Release build
cargo build --release
```

### Key Dependencies

| Crate | Purpose |
|-------|---------|
| gtk4 | GTK4 bindings |
| libadwaita | Adwaita widgets and styling |
| gtk4-layer-shell | Wayland layer shell protocol |
| serde / serde_json | JSON serialization |
| chrono | Timestamp handling |
| toml | Configuration parsing |

### Adding a New Language

1. Edit `src/i18n.rs`
2. Add a new locale HashMap following the existing pattern:
   ```rust
   let mut de_de: HashMap<&'static str, &'static str> = HashMap::new();
   de_de.insert("clear", "Löschen");
   // ... add all translations
   strings.insert("de_DE", de_de);
   ```

### Clipboard Detection Flow

```
wl-paste --watch echo CHANGED
         │
         ▼
   check_clipboard_content()
         │
         ├─► Check for image/* MIME types
         │   └─► Save image data to /tmp/panox-images/
         │
         ├─► Check for text/uri-list (file copies)
         │   └─► If image file → return path as "image" type
         │
         └─► Get text/plain content
             └─► Return as "text" type
```

### UI Refresh Mechanism

The UI uses GIO's `FileMonitor` to watch `/tmp/panox-daily.json`. When the daemon writes new content, the monitor triggers a refresh callback that rebuilds the card view.

### Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test with both daemon and GUI
5. Submit a pull request

### Building Packages

**Arch Linux:**
```bash
makepkg -si
```

**Debian/Ubuntu:**
```bash
dpkg-buildpackage -b
sudo dpkg -i ../panox_*.deb
```

## License

MIT License - see [LICENSE](LICENSE) for details.

## Author

**Berk COŞAR** - [GitHub](https://github.com/cosarberk)
