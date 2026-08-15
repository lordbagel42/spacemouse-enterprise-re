/*
 * sme-panel — drive the SpaceMouse Enterprise 640x150 LCD from Linux.
 *
 * Implements SpaceMouse-Enterprise-Protocol.md section 3: claim the vendor
 * interface, build a BGR565 framebuffer padded to 0x2EE00, deflate it with
 * Z_FIXED, strip the 2-byte zlib header, then write a 512-byte descriptor
 * followed by the payload to bulk EP 0x01.
 *
 * The two things that silently break the panel, both handled here:
 *   - dynamic-Huffman deflate is discarded by the firmware  -> Z_FIXED
 *   - header bit 0x04 left set replays a wipe every frame   -> first frame only
 *
 * The stream is stateful (section 3.7): abandoning a payload part-way desyncs the
 * device until it is re-enumerated. Signals therefore only set a flag; the frame
 * in flight always finishes.
 *
 *   cc -O2 -o sme-panel sme-panel.c -lusb-1.0 -lz
 */

#define _POSIX_C_SOURCE 200809L

#include <errno.h>
#include <inttypes.h>
#include <signal.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#include <libusb-1.0/libusb.h>
#include <zlib.h>

#define VID 0x256f
#define PID 0xc633

#define PANEL_W 640
#define PANEL_H 150
#define PANEL_STRIDE (PANEL_W * 2)
#define PANEL_PIXELS (PANEL_STRIDE * PANEL_H) /* 192000 — what is actually displayed */
#define PANEL_FB 192512                       /* 0x2F000 — what we compress; 512 B of slack */

#define IFACE_DISPLAY 0
#define EP_DISPLAY 0x01
#define HDR_LEN 512

/* Header constants from section 3.3 — inherited 320x240 bounding box, reproduce verbatim. */
#define HDR_CONST_A 0x013F
#define HDR_CONST_B 0x00EF

static volatile sig_atomic_t g_stop = 0;
static bool g_verbose = false;

static void on_signal(int sig)
{
	(void)sig;
	g_stop = 1; /* the writer drains; never abort a payload mid-flight */
}

static void vrb(const char *fmt, ...)
{
	if (!g_verbose)
		return;
	va_list ap;
	va_start(ap, fmt);
	fprintf(stderr, "[sme] ");
	vfprintf(stderr, fmt, ap);
	va_end(ap);
}

static double now_ms(void)
{
	struct timespec ts;
	clock_gettime(CLOCK_MONOTONIC, &ts);
	return ts.tv_sec * 1000.0 + ts.tv_nsec / 1e6;
}

static void sleep_ms(double ms)
{
	if (ms <= 0)
		return;
	struct timespec ts = { (time_t)(ms / 1000.0), (long)((ms - (long)(ms / 1000.0) * 1000.0) * 1e6) };
	nanosleep(&ts, NULL);
}

/* ---------------------------------------------------------------- framebuffer */

static inline void put_px(uint8_t *fb, int x, int y, uint8_t r, uint8_t g, uint8_t b)
{
	if (x < 0 || x >= PANEL_W || y < 0 || y >= PANEL_H)
		return;
	/* BGR565 — blue in the high bits (section 3.1) */
	uint16_t px = (uint16_t)(((b >> 3) << 11) | ((g >> 2) << 5) | (r >> 3));
	size_t o = (size_t)y * PANEL_STRIDE + (size_t)x * 2;
	fb[o] = (uint8_t)(px & 0xFF);
	fb[o + 1] = (uint8_t)(px >> 8);
}

static void fb_from_rgb24(uint8_t *fb, const uint8_t *rgb)
{
	for (int y = 0; y < PANEL_H; y++)
		for (int x = 0; x < PANEL_W; x++) {
			const uint8_t *p = rgb + ((size_t)y * PANEL_W + x) * 3;
			put_px(fb, x, y, p[0], p[1], p[2]);
		}
}

/* --------------------------------------------------------------- test patterns */

static void pattern_solid(uint8_t *fb, uint8_t r, uint8_t g, uint8_t b)
{
	for (int y = 0; y < PANEL_H; y++)
		for (int x = 0; x < PANEL_W; x++)
			put_px(fb, x, y, r, g, b);
}

static void pattern_bars(uint8_t *fb)
{
	static const uint8_t c[8][3] = {
		{ 255, 255, 255 }, { 255, 255, 0 }, { 0, 255, 255 }, { 0, 255, 0 },
		{ 255, 0, 255 },   { 255, 0, 0 },   { 0, 0, 255 },   { 0, 0, 0 },
	};
	for (int y = 0; y < PANEL_H; y++)
		for (int x = 0; x < PANEL_W; x++) {
			int i = x * 8 / PANEL_W;
			put_px(fb, x, y, c[i][0], c[i][1], c[i][2]);
		}
}

/* Deliberately asymmetric: proves orientation, channel order and stride at a glance. */
static void pattern_probe(uint8_t *fb)
{
	for (int y = 0; y < PANEL_H; y++)
		for (int x = 0; x < PANEL_W; x++) {
			uint8_t r = 0, g = 0, b = 0;
			if (y < 40) {
				/* pure-channel thirds: left R, middle G, right B */
				if (x < PANEL_W / 3)
					r = 255;
				else if (x < 2 * PANEL_W / 3)
					g = 255;
				else
					b = 255;
			} else if (y < 80) {
				r = g = b = (uint8_t)(x * 255 / (PANEL_W - 1)); /* grey ramp */
			} else {
				r = (uint8_t)(x * 255 / (PANEL_W - 1));
				g = (uint8_t)(y * 255 / (PANEL_H - 1));
				b = (uint8_t)(255 - x * 255 / (PANEL_W - 1));
			}
			/* 1px white border, and a solid white block in the TOP-LEFT corner only */
			if (x == 0 || y == 0 || x == PANEL_W - 1 || y == PANEL_H - 1)
				r = g = b = 255;
			if (x < 24 && y < 24)
				r = g = b = 255;
			put_px(fb, x, y, r, g, b);
		}
}

static void pattern_grid(uint8_t *fb)
{
	for (int y = 0; y < PANEL_H; y++)
		for (int x = 0; x < PANEL_W; x++) {
			bool line = (x % 32 == 0) || (y % 30 == 0) || x == PANEL_W - 1 || y == PANEL_H - 1;
			put_px(fb, x, y, line ? 0 : 20, line ? 255 : 20, line ? 120 : 24);
		}
}

/* ------------------------------------------------------------------- transport */

struct panel {
	libusb_context *ctx;
	libusb_device_handle *h;
	bool claimed;
	bool sent_frame;
	FILE *dry; /* --dry-run: write the wire bytes here instead of to USB */
};

static int panel_open_ex(struct panel *p, bool quiet)
{
	int rc = libusb_init(&p->ctx);
	if (rc < 0) {
		if (!quiet)
			fprintf(stderr, "libusb_init: %s\n", libusb_error_name(rc));
		p->ctx = NULL;
		return -1;
	}
	p->h = libusb_open_device_with_vid_pid(p->ctx, VID, PID);
	if (!p->h) {
		if (!quiet)
			fprintf(stderr,
				"SpaceMouse Enterprise (%04x:%04x) not found, or no permission to open it.\n"
				"Install the udev rule: linux/99-3dconnexion-spacemouse.rules\n",
				VID, PID);
		libusb_exit(p->ctx);
		p->ctx = NULL;
		return -1;
	}
	libusb_set_auto_detach_kernel_driver(p->h, 1);

	rc = libusb_claim_interface(p->h, IFACE_DISPLAY);
	if (rc < 0) {
		if (!quiet)
			fprintf(stderr, "claim interface %d: %s\n", IFACE_DISPLAY, libusb_error_name(rc));
		libusb_close(p->h);
		libusb_exit(p->ctx);
		p->h = NULL;
		p->ctx = NULL;
		return -1;
	}
	p->claimed = true;
	vrb("claimed interface %d, EP 0x%02x\n", IFACE_DISPLAY, EP_DISPLAY);
	return 0;
}

static int panel_open(struct panel *p) { return panel_open_ex(p, false); }
static int panel_open_quiet(struct panel *p) { return panel_open_ex(p, true); }

static void panel_close(struct panel *p)
{
	if (p->dry && p->dry != stdout)
		fclose(p->dry);
	if (p->claimed)
		libusb_release_interface(p->h, IFACE_DISPLAY);
	if (p->h)
		libusb_close(p->h);
	if (p->ctx)
		libusb_exit(p->ctx);
	memset(p, 0, sizeof *p);
}

/*
 * Write every byte, resuming after a timeout. A partial bulk write is exactly the
 * situation that desyncs the device (section 3.7), so a short transfer is resumed
 * from where it stopped rather than restarted or abandoned.
 */
static int bulk_all(struct panel *p, const uint8_t *buf, size_t len)
{
	if (p->dry)
		return fwrite(buf, 1, len, p->dry) == len ? 0 : -1;

	size_t off = 0;
	int stalls = 0;
	while (off < len) {
		int n = 0;
		int chunk = (int)(len - off > 262144 ? 262144 : len - off);
		int rc = libusb_bulk_transfer(p->h, EP_DISPLAY, (unsigned char *)(buf + off), chunk, &n, 3000);
		if (n > 0) {
			off += (size_t)n;
			stalls = 0;
			continue;
		}
		if (rc == LIBUSB_ERROR_TIMEOUT) {
			if (++stalls > 5) {
				fprintf(stderr, "bulk write stalled at %zu/%zu bytes — the panel is "
						"probably desynced; run: sme-panel --reset\n",
					off, len);
				return -1;
			}
			continue;
		}
		if (rc == LIBUSB_ERROR_NO_DEVICE)
			return -2; /* unplugged — recoverable by reopening after re-enumeration */
		fprintf(stderr, "bulk write failed at %zu/%zu: %s\n", off, len, libusb_error_name(rc));
		return -1;
	}
	return 0;
}

/* zlib with Z_FIXED, minus the 2-byte header. Caller frees. */
static uint8_t *encode_frame(const uint8_t *fb, size_t *out_len)
{
	z_stream s;
	memset(&s, 0, sizeof s);
	int rc = deflateInit2(&s, Z_DEFAULT_COMPRESSION, Z_DEFLATED, 15, 8, Z_FIXED);
	if (rc != Z_OK) {
		fprintf(stderr, "deflateInit2: %d\n", rc);
		return NULL;
	}
	uLong cap = deflateBound(&s, PANEL_FB) + 64;
	uint8_t *z = malloc(cap);
	if (!z) {
		deflateEnd(&s);
		return NULL;
	}
	s.next_in = (Bytef *)fb;
	s.avail_in = PANEL_FB;
	s.next_out = z;
	s.avail_out = (uInt)cap;
	rc = deflate(&s, Z_FINISH);
	if (rc != Z_STREAM_END) {
		fprintf(stderr, "deflate: %d\n", rc);
		deflateEnd(&s);
		free(z);
		return NULL;
	}
	size_t total = s.total_out;
	deflateEnd(&s);

	if (total < 3) {
		free(z);
		return NULL;
	}
	/* Drop the 2-byte zlib header; the big-endian Adler-32 trailer stays. */
	memmove(z, z + 2, total - 2);
	*out_len = total - 2;
	return z;
}

static int panel_send(struct panel *p, const uint8_t *fb, bool slide, double *enc_ms, size_t *payload_out)
{
	double t0 = now_ms();
	size_t plen = 0;
	uint8_t *payload = encode_frame(fb, &plen);
	if (!payload)
		return -1;
	if (enc_ms)
		*enc_ms = now_ms() - t0;
	if (payload_out)
		*payload_out = plen;

	uint8_t hdr[HDR_LEN];
	memset(hdr, 0, sizeof hdr);
	hdr[0] = (uint8_t)(0x11 | (slide ? 0x04 : 0x00)); /* 0x15 first frame, 0x11 after */
	hdr[1] = 0x0f;
	hdr[2] = (uint8_t)(plen & 0xFF);
	hdr[3] = (uint8_t)((plen >> 8) & 0xFF);
	hdr[4] = (uint8_t)((plen >> 16) & 0xFF);
	hdr[5] = (uint8_t)((plen >> 24) & 0xFF);
	hdr[11] = (uint8_t)(HDR_CONST_A & 0xFF);
	hdr[12] = (uint8_t)(HDR_CONST_A >> 8);
	hdr[13] = (uint8_t)(HDR_CONST_B & 0xFF);
	hdr[14] = (uint8_t)(HDR_CONST_B >> 8);
	hdr[15] = 0x0f;

	int rc = bulk_all(p, hdr, HDR_LEN);
	if (rc == 0)
		rc = bulk_all(p, payload, plen);
	free(payload);
	if (rc < 0)
		return rc; /* -2 propagates "device went away" to the caller */
	p->sent_frame = true;
	return 0;
}

/* ------------------------------------------------------------------------ main */

static int read_exact(FILE *f, uint8_t *buf, size_t len)
{
	size_t got = 0;
	while (got < len) {
		size_t n = fread(buf + got, 1, len - got, f);
		if (n == 0)
			return got == 0 ? 0 : -1; /* 0 = clean EOF, -1 = short frame */
		got += n;
	}
	return 1;
}

static void usage(void)
{
	fputs("sme-panel — SpaceMouse Enterprise 640x150 LCD\n"
	      "\n"
	      "  sme-panel --pattern probe|bars|grid|black|white\n"
	      "  sme-panel --rgb24 FILE|-        640x150 raw RGB24 (288000 B), '-' = stdin\n"
	      "  sme-panel --stream              read RGB24 frames from stdin until EOF\n"
	      "  sme-panel --reset               USB-reset the device (recovers a desynced panel)\n"
	      "\n"
	      "Options:\n"
	      "  --kbps N      byte-rate cap, kB/s (default 48; 0 = unlimited)\n"
	      "  --fps N       additional frame-rate cap for --stream\n"
	      "  --no-slide    suppress the slide-in transition on the first frame\n"
	      "  --slide       force the transition on this frame\n"
	      "  --no-skip     send unchanged frames instead of dropping them\n"
	      "  --dry-run F   write the wire bytes to F instead of the device (no USB access)\n"
	      "  -v            report payload size and timing per frame\n",
	      stderr);
}

int main(int argc, char **argv)
{
	enum { SRC_NONE, SRC_PATTERN, SRC_RGB24, SRC_STREAM } src = SRC_NONE;
	const char *pattern = NULL, *path = NULL, *dry_path = NULL;
	double kbps = 48.0, fps = 0.0;
	int slide_opt = -1; /* -1 auto (first frame only), 0 off, 1 on */
	bool skip_same = true, do_reset = false;

	for (int i = 1; i < argc; i++) {
		const char *a = argv[i];
		if (!strcmp(a, "--pattern") && i + 1 < argc) {
			src = SRC_PATTERN;
			pattern = argv[++i];
		} else if (!strcmp(a, "--rgb24") && i + 1 < argc) {
			src = SRC_RGB24;
			path = argv[++i];
		} else if (!strcmp(a, "--stream")) {
			src = SRC_STREAM;
		} else if (!strcmp(a, "--reset")) {
			do_reset = true;
		} else if (!strcmp(a, "--dry-run") && i + 1 < argc) {
			dry_path = argv[++i];
		} else if (!strcmp(a, "--kbps") && i + 1 < argc) {
			kbps = atof(argv[++i]);
		} else if (!strcmp(a, "--fps") && i + 1 < argc) {
			fps = atof(argv[++i]);
		} else if (!strcmp(a, "--no-slide")) {
			slide_opt = 0;
		} else if (!strcmp(a, "--slide")) {
			slide_opt = 1;
		} else if (!strcmp(a, "--no-skip")) {
			skip_same = false;
		} else if (!strcmp(a, "-v")) {
			g_verbose = true;
		} else if (!strcmp(a, "-h") || !strcmp(a, "--help")) {
			usage();
			return 0;
		} else {
			fprintf(stderr, "unknown argument: %s\n", a);
			usage();
			return 2;
		}
	}
	if (src == SRC_NONE && !do_reset) {
		usage();
		return 2;
	}

	struct sigaction sa;
	memset(&sa, 0, sizeof sa);
	sa.sa_handler = on_signal;
	sigaction(SIGINT, &sa, NULL);
	sigaction(SIGTERM, &sa, NULL);
	sigaction(SIGHUP, &sa, NULL);

	struct panel p;
	memset(&p, 0, sizeof p);
	if (dry_path) {
		p.dry = (!strcmp(dry_path, "-")) ? stdout : fopen(dry_path, "wb");
		if (!p.dry) {
			fprintf(stderr, "open %s: %s\n", dry_path, strerror(errno));
			return 1;
		}
		vrb("dry run — writing wire bytes to %s, device untouched\n", dry_path);
	} else if (panel_open(&p) < 0) {
		return 1;
	}

	if (do_reset) {
		vrb("libusb_reset_device — re-enumerating\n");
		int rc = libusb_reset_device(p.h);
		fprintf(stderr, "reset: %s\n", rc == 0 ? "ok" : libusb_error_name(rc));
		panel_close(&p);
		return rc == 0 ? 0 : 1;
	}

	uint8_t *fb = calloc(1, PANEL_FB);
	uint8_t *prev = calloc(1, PANEL_FB);
	uint8_t *rgb = malloc((size_t)PANEL_W * PANEL_H * 3);
	if (!fb || !prev || !rgb) {
		fprintf(stderr, "out of memory\n");
		panel_close(&p);
		return 1;
	}
	bool have_prev = false;
	int rv = 0;
	long frames = 0;

	if (src == SRC_PATTERN) {
		if (!strcmp(pattern, "probe"))
			pattern_probe(fb);
		else if (!strcmp(pattern, "bars"))
			pattern_bars(fb);
		else if (!strcmp(pattern, "grid"))
			pattern_grid(fb);
		else if (!strcmp(pattern, "black"))
			pattern_solid(fb, 0, 0, 0);
		else if (!strcmp(pattern, "white"))
			pattern_solid(fb, 255, 255, 255);
		else {
			fprintf(stderr, "unknown pattern: %s\n", pattern);
			rv = 2;
			goto out;
		}
		double enc = 0;
		size_t plen = 0;
		double t0 = now_ms();
		if (panel_send(&p, fb, slide_opt != 0, &enc, &plen) < 0) {
			rv = 1;
			goto out;
		}
		fprintf(stderr, "sent %s: payload %zu B (%.1fx), encode %.1f ms, total %.1f ms\n", pattern, plen,
			(double)PANEL_FB / (double)plen, enc, now_ms() - t0);
		goto out;
	}

	FILE *in = NULL;
	if (src == SRC_RGB24) {
		in = (!strcmp(path, "-")) ? stdin : fopen(path, "rb");
		if (!in) {
			fprintf(stderr, "open %s: %s\n", path, strerror(errno));
			rv = 1;
			goto out;
		}
	} else {
		in = stdin;
	}

	const size_t rgb_len = (size_t)PANEL_W * PANEL_H * 3;
	double next_due = now_ms();

	for (;;) {
		int r = read_exact(in, rgb, rgb_len);
		if (r == 0)
			break;
		if (r < 0) {
			fprintf(stderr, "short frame on input (need %zu bytes)\n", rgb_len);
			rv = 1;
			break;
		}
		fb_from_rgb24(fb, rgb);

		if (skip_same && have_prev && memcmp(fb, prev, PANEL_FB) == 0) {
			if (src == SRC_RGB24)
				break;
			if (g_stop)
				break;
			continue;
		}

		double wait = next_due - now_ms();
		if (wait > 0)
			sleep_ms(wait);

		double enc = 0;
		size_t plen = 0;
		double t0 = now_ms();
		bool slide = (slide_opt == 1) || (slide_opt == -1 && !p.sent_frame);
		int srv = panel_send(&p, fb, slide, &enc, &plen);
		if (srv == -2 && src == SRC_STREAM) {
			/* Unplugged. Re-enumeration resets the device's parser, so reopening and
			 * sending a fresh first frame is the correct recovery. */
			fprintf(stderr, "[sme] device gone — waiting for it to come back\n");
			panel_close(&p);
			memset(&p, 0, sizeof p);
			while (!g_stop && panel_open_quiet(&p) < 0)
				sleep_ms(300);
			if (g_stop)
				break;
			fprintf(stderr, "[sme] reconnected\n");
			have_prev = false; /* force a resend; the panel lost its contents */
			continue;
		}
		if (srv < 0) {
			rv = 1;
			break;
		}
		double dt = now_ms() - t0;
		frames++;
		vrb("frame %ld: payload %zu B (%.1fx) encode %.1f ms send %.1f ms\n", frames, plen,
		    (double)PANEL_FB / (double)plen, enc, dt - enc);

		memcpy(prev, fb, PANEL_FB);
		have_prev = true;

		/* Politeness pacing (section 3.8): budget by bytes, not by frames. */
		double t = now_ms();
		next_due = t;
		if (kbps > 0)
			next_due += ((double)(plen + HDR_LEN) / 1024.0) / kbps * 1000.0 - dt;
		if (fps > 0) {
			double by_fps = t + 1000.0 / fps - dt;
			if (by_fps > next_due)
				next_due = by_fps;
		}
		if (next_due < t)
			next_due = t;

		if (src == SRC_RGB24)
			break;
		if (g_stop) {
			vrb("stopping after a complete frame\n");
			break;
		}
	}
	if (in && in != stdin)
		fclose(in);

out:
	free(fb);
	free(prev);
	free(rgb);
	panel_close(&p);
	return rv;
}
