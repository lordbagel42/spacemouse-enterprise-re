CC      ?= cc
CFLAGS  ?= -O2 -std=c11 -Wall -Wextra -Wno-unused-parameter
PREFIX  ?= $(HOME)/.local

USB_CFLAGS := $(shell pkg-config --cflags libusb-1.0 zlib 2>/dev/null)
USB_LIBS   := $(shell pkg-config --libs   libusb-1.0 zlib 2>/dev/null || echo -lusb-1.0 -lz)

BINS := sme-panel sme-hid

all: $(BINS)

sme-panel: sme-panel.c
	$(CC) $(CFLAGS) $(USB_CFLAGS) -o $@ $< $(USB_LIBS)

sme-hid: sme-hid.c
	$(CC) $(CFLAGS) -o $@ $<

install: $(BINS)
	install -d $(PREFIX)/bin
	install -m 0755 $(BINS) $(PREFIX)/bin/

# One-time, needs root. Without it the /dev nodes are root-only.
install-udev:
	sudo install -m 0644 99-3dconnexion-spacemouse.rules /etc/udev/rules.d/
	sudo udevadm control --reload-rules
	sudo udevadm trigger --subsystem-match=usb --subsystem-match=hidraw

clean:
	rm -f $(BINS)

.PHONY: all install install-udev clean
