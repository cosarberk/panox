PREFIX ?= /usr/local
BINDIR = $(PREFIX)/bin
DATADIR = $(PREFIX)/share
SYSCONFDIR ?= /etc

.PHONY: all build install uninstall clean

all: build

build:
	cargo build --release

install: build
	# Binary
	install -Dm755 target/release/panox $(DESTDIR)$(BINDIR)/panox

	# Desktop file
	install -Dm644 data/panox.desktop $(DESTDIR)$(DATADIR)/applications/panox.desktop

	# Autostart
	install -Dm644 data/panox-daemon.desktop $(DESTDIR)$(SYSCONFDIR)/xdg/autostart/panox-daemon.desktop

	# Systemd user service
	install -Dm644 data/panox-daemon.service $(DESTDIR)/usr/lib/systemd/user/panox-daemon.service

	# Icon
	install -Dm644 data/icons/panox.svg $(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/panox.svg

	# Update icon cache
	-gtk-update-icon-cache -f -t $(DESTDIR)$(DATADIR)/icons/hicolor 2>/dev/null || true

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/panox
	rm -f $(DESTDIR)$(DATADIR)/applications/panox.desktop
	rm -f $(DESTDIR)$(SYSCONFDIR)/xdg/autostart/panox-daemon.desktop
	rm -f $(DESTDIR)/usr/lib/systemd/user/panox-daemon.service
	rm -f $(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/panox.svg

clean:
	cargo clean
