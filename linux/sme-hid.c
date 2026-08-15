/*
 * sme-hid — SpaceMouse Enterprise HID side: configuration, LED, motion, buttons.
 *
 * Implements SpaceMouse-Enterprise-Protocol.md sections 2 and 4 over /dev/hidraw.
 * Feature reports carry configuration (brightness, the base block); the LED is an
 * output report; motion and buttons arrive on the interrupt IN endpoint.
 *
 * Reports 0x05, 0x07, 0x0B and 0x19 are write-only and unidentified — section 4.1
 * warns they may touch factory calibration, so nothing here writes them.
 *
 *   cc -O2 -o sme-hid sme-hid.c
 */

#define _POSIX_C_SOURCE 200809L

#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <time.h>
#include <unistd.h>

#include <linux/hidraw.h>

#define VID 0x256f
#define PID 0xc633

static volatile sig_atomic_t g_stop = 0;
static void on_signal(int s) { (void)s; g_stop = 1; }

/* ------------------------------------------------------------------ device open */

/* The Enterprise exposes one hidraw node (interface 1). Match on HID_ID in uevent.
 * The node number is not stable across replugs, so this is re-run on reconnect. */
static int open_hidraw(char *path_out, size_t path_len, bool quiet)
{
	DIR *d = opendir("/sys/class/hidraw");
	if (!d) {
		if (!quiet)
			fprintf(stderr, "opendir /sys/class/hidraw: %s\n", strerror(errno));
		return -1;
	}
	struct dirent *e;
	char want[64];
	snprintf(want, sizeof want, "HID_ID=0003:%08X:%08X", VID, PID);

	int fd = -1;
	while ((e = readdir(d))) {
		if (strncmp(e->d_name, "hidraw", 6) != 0)
			continue;
		char up[sizeof e->d_name + 64];
		snprintf(up, sizeof up, "/sys/class/hidraw/%s/device/uevent", e->d_name);
		FILE *f = fopen(up, "r");
		if (!f)
			continue;
		char line[256];
		bool hit = false;
		while (fgets(line, sizeof line, f))
			if (strstr(line, want)) {
				hit = true;
				break;
			}
		fclose(f);
		if (!hit)
			continue;

		if (strlen(e->d_name) > 24) /* "hidrawNN" — anything longer is not ours */
			continue;
		char dev[32];
		snprintf(dev, sizeof dev, "/dev/%s", e->d_name);
		fd = open(dev, O_RDWR);
		if (fd < 0) {
			if (!quiet) {
				fprintf(stderr, "open %s: %s\n", dev, strerror(errno));
				fprintf(stderr, "Install the udev rule: linux/99-3dconnexion-spacemouse.rules\n");
			}
			closedir(d);
			return -1;
		}
		if (path_out)
			snprintf(path_out, path_len, "%s", dev);
		break;
	}
	closedir(d);
	if (fd < 0 && !quiet)
		fprintf(stderr, "SpaceMouse Enterprise (%04x:%04x) HID interface not found.\n", VID, PID);
	return fd;
}

/* --------------------------------------------------------------- report helpers */

static int feature_set(int fd, const uint8_t *buf, size_t len)
{
	int rc = ioctl(fd, HIDIOCSFEATURE(len), buf);
	if (rc < 0)
		fprintf(stderr, "SET feature 0x%02x: %s\n", buf[0], strerror(errno));
	return rc;
}

static int feature_get(int fd, uint8_t id, uint8_t *buf, size_t len)
{
	memset(buf, 0, len);
	buf[0] = id;
	return ioctl(fd, HIDIOCGFEATURE(len), buf);
}

static void hexdump(const uint8_t *b, int n)
{
	for (int i = 0; i < n; i++)
		printf("%02x%s", b[i], i + 1 < n ? " " : "");
}

/* Section 4.4: three constant writes the macOS driver applies only to 0xC633. */
static int base_config(int fd)
{
	static const uint8_t brightness[] = { 0x11, 0x64 };
	static const uint8_t behaviour[] = { 0x14, 0xfc, 0xff, 0x07, 0x1c };
	static const uint8_t unknown15[] = { 0x15, 0x64 };
	if (feature_set(fd, brightness, sizeof brightness) < 0)
		return -1;
	if (feature_set(fd, behaviour, sizeof behaviour) < 0)
		return -1;
	if (feature_set(fd, unknown15, sizeof unknown15) < 0)
		return -1;
	puts("base configuration applied: 11 64 / 14 fc ff 07 1c / 15 64");
	return 0;
}

/* ------------------------------------------------------------------ button names */

/* HID Button usage n -> V3DK index n+13 (section 2.5). */
static const char *const V3DK[32] = {
	NULL,        "MENU",  "FIT",   "TOP",     "LEFT",    "RIGHT",  "FRONT", "BOTTOM",
	"BACK",      "ROLL_CW", "ROLL_CCW", "ISO1", "ISO2",   "1",      "2",     "3",
	"4",         "5",     "6",     "7",       "8",       "9",      "10",    "ESC",
	"ALT",       "SHIFT", "CTRL",  "ROTATE",  "PAN/ZOOM", "DOM_AXIS", "PLUS", "MINUS",
};

static const char *button_name(int usage)
{
	if (usage >= 1 && usage <= 31 && V3DK[usage])
		return V3DK[usage];
	return "?";
}

/* ------------------------------------------------------------------- monitor mode */

/*
 * Wait for the device to come back after a replug. The hidraw node number is not
 * stable across re-enumeration, so this rescans sysfs rather than reopening the
 * old path. Returns the new fd, or -1 if interrupted.
 */
static int wait_for_device(char *path, size_t path_len)
{
	fprintf(stderr, "device gone — waiting for it to come back (Ctrl-C to stop)\n");
	while (!g_stop) {
		int fd = open_hidraw(path, path_len, true);
		if (fd >= 0) {
			fprintf(stderr, "reconnected on %s\n", path);
			return fd;
		}
		struct timespec ts = { 0, 300000000L }; /* 300 ms */
		nanosleep(&ts, NULL);
	}
	return -1;
}

static int monitor(int fd, bool raw, char *path, size_t path_len)
{
	uint8_t buf[64];
	uint32_t prev_btns = 0;
	bool have_prev = false;

	fprintf(stderr, "monitoring — move the puck, press buttons. Ctrl-C to stop.\n");
	while (!g_stop) {
		ssize_t n = read(fd, buf, sizeof buf);
		if (n < 0) {
			if (errno == EINTR)
				break;
			/* ENODEV/EIO mean the device was unplugged — recover rather than exit. */
			if (errno == ENODEV || errno == EIO) {
				close(fd);
				fd = wait_for_device(path, path_len);
				if (fd < 0)
					break;
				have_prev = false; /* button state is unknown after a replug */
				prev_btns = 0;
				continue;
			}
			fprintf(stderr, "read: %s\n", strerror(errno));
			close(fd);
			return -1;
		}
		if (n == 0)
			continue;
		if (raw) {
			printf("%2zd  ", n);
			hexdump(buf, (int)n);
			printf("\n");
			fflush(stdout);
			continue;
		}

		switch (buf[0]) {
		case 0x01: { /* motion: six signed LE16, +/-350 */
			if (n < 13)
				break;
			int16_t a[6];
			for (int i = 0; i < 6; i++)
				a[i] = (int16_t)(buf[1 + i * 2] | (buf[2 + i * 2] << 8));
			printf("motion  X%+5d Y%+5d Z%+5d  Rx%+5d Ry%+5d Rz%+5d%s\n", a[0], a[1], a[2], a[3],
			       a[4], a[5],
			       (a[0] || a[1] || a[2] || a[3] || a[4] || a[5]) ? "" : "   (centred)");
			break;
		}
		case 0x03: { /* 31-bit button bitmap */
			if (n < 5)
				break;
			uint32_t m = (uint32_t)buf[1] | ((uint32_t)buf[2] << 8) | ((uint32_t)buf[3] << 16) |
				     ((uint32_t)buf[4] << 24);
			uint32_t changed = have_prev ? (m ^ prev_btns) : m;
			for (int bit = 0; bit < 31; bit++) {
				if (!(changed & (1u << bit)))
					continue;
				int usage = bit + 1;
				printf("button  %-10s usage %2d  V3DK %2d  %s\n", button_name(usage), usage,
				       usage + 13, (m & (1u << bit)) ? "DOWN" : "up");
			}
			prev_btns = m;
			have_prev = true;
			break;
		}
		case 0x1c: { /* the only path for the extended keys */
			/* The descriptor declares this as Input(Array): Report Size 16, Count 6 —
			 * i.e. six LE16 slots each holding a usage index, like keyboard rollover.
			 * Reading only byte 1 works for a single key but drops simultaneous ones. */
			for (int slot = 0; slot < 6 && 1 + slot * 2 + 1 < n; slot++) {
				int code = buf[1 + slot * 2] | (buf[2 + slot * 2] << 8);
				if (code == 0)
					continue;
				if (code <= 31)
					printf("scan    %d  (= %s)%s\n", code, button_name(code),
					       slot ? "  [rollover slot]" : "");
				else
					printf("scan    %d  EXTENDED KEY (not in the 31-bit map)%s\n", code,
					       slot ? "  [rollover slot]" : "");
			}
			break;
		}
		case 0x1d:
			printf("report 0x1D fired (undocumented): ");
			hexdump(buf, (int)n);
			printf("\n");
			break;
		default:
			printf("report 0x%02x: ", buf[0]);
			hexdump(buf, (int)n);
			printf("\n");
			break;
		}
		fflush(stdout);
	}
	close(fd);
	return 0;
}

/* ------------------------------------------------------------------------- info */

static void info(int fd)
{
	struct hidraw_devinfo di;
	if (ioctl(fd, HIDIOCGRAWINFO, &di) == 0)
		printf("bus %d  vid %04x  pid %04x\n", di.bustype, di.vendor & 0xffff, di.product & 0xffff);
	char name[256] = { 0 };
	if (ioctl(fd, HIDIOCGRAWNAME(sizeof name), name) >= 0)
		printf("name   %s\n", name);

	/* Readable feature reports only. Write-only IDs are deliberately not probed. */
	static const struct {
		uint8_t id;
		int len; /* data bytes, excluding the report-ID byte */
		const char *what;
	} R[] = {
		{ 0x06, 1, "unknown (expect 0x03)" },
		{ 0x08, 7, "device identity (static)" },
		{ 0x09, 7, "live raw sensor" },
		{ 0x0A, 7, "live raw sensor" },
		{ 0x13, 1, "unknown (expect 0x1a)" },
		{ 0x14, 4, "behaviour block (expect fc ff 07 1c)" },
		{ 0x15, 1, "unknown (expect 0x64)" },
		{ 0x1A, 7, "unknown (expect zeros)" },
	};
	puts("\nfeature reports:");
	for (size_t i = 0; i < sizeof R / sizeof R[0]; i++) {
		uint8_t b[16];
		int rc = feature_get(fd, R[i].id, b, (size_t)R[i].len + 1);
		printf("  0x%02x  ", R[i].id);
		if (rc < 0) {
			printf("%-24s(%s)\n", "-- not readable --", strerror(errno));
			continue;
		}
		char hex[64] = { 0 };
		int off = 0;
		for (int k = 1; k <= R[i].len; k++)
			off += snprintf(hex + off, sizeof hex - off, "%02x ", b[k]);
		printf("%-24s%s\n", hex, R[i].what);
	}
}

static void sensors(int fd, bool watch)
{
	do {
		uint8_t a[8], b[8];
		int r1 = feature_get(fd, 0x09, a, 8);
		int r2 = feature_get(fd, 0x0A, b, 8);
		printf("0x09 ");
		if (r1 < 0)
			printf("err");
		else
			hexdump(a + 1, 7);
		printf("   0x0A ");
		if (r2 < 0)
			printf("err");
		else
			hexdump(b + 1, 7);
		printf("\n");
		fflush(stdout);
		if (watch) {
			struct timespec ts = { 0, 200000000L };
			nanosleep(&ts, NULL);
		}
	} while (watch && !g_stop);
}

static void dump_descriptor(int fd)
{
	struct hidraw_report_descriptor rd;
	int size = 0;
	if (ioctl(fd, HIDIOCGRDESCSIZE, &size) < 0) {
		fprintf(stderr, "HIDIOCGRDESCSIZE: %s\n", strerror(errno));
		return;
	}
	rd.size = (uint32_t)size;
	if (ioctl(fd, HIDIOCGRDESC, &rd) < 0) {
		fprintf(stderr, "HIDIOCGRDESC: %s\n", strerror(errno));
		return;
	}
	printf("report descriptor, %d bytes:\n", size);
	for (int i = 0; i < size; i++)
		printf("%02x%s", rd.value[i], (i % 16 == 15 || i == size - 1) ? "\n" : " ");
}

/* ------------------------------------------------------------------------- main */

static void usage(void)
{
	fputs("sme-hid — SpaceMouse Enterprise configuration and input\n"
	      "\n"
	      "  sme-hid info                 identity + readable feature reports\n"
	      "  sme-hid init                 send the base configuration sequence\n"
	      "  sme-hid brightness 0..100    LCD brightness (feature 0x11)\n"
	      "  sme-hid led on|off           status LED (output report 0x04)\n"
	      "  sme-hid splash               set the splash flag (feature 0x0F = 1)\n"
	      "  sme-hid monitor [--raw]      decode motion, buttons and scan codes\n"
	      "  sme-hid sensors [--watch]    live raw sensor feature reports 0x09/0x0A\n"
	      "  sme-hid descriptor           dump the HID report descriptor\n",
	      stderr);
}

int main(int argc, char **argv)
{
	if (argc < 2) {
		usage();
		return 2;
	}
	struct sigaction sa;
	memset(&sa, 0, sizeof sa);
	sa.sa_handler = on_signal;
	sigaction(SIGINT, &sa, NULL);
	sigaction(SIGTERM, &sa, NULL);

	char path[64] = { 0 };
	int fd = open_hidraw(path, sizeof path, false);
	if (fd < 0)
		return 1;

	const char *cmd = argv[1];
	int rv = 0;

	if (!strcmp(cmd, "info")) {
		printf("node   %s\n", path);
		info(fd);
	} else if (!strcmp(cmd, "init")) {
		rv = base_config(fd) < 0 ? 1 : 0;
	} else if (!strcmp(cmd, "brightness") && argc >= 3) {
		int lvl = atoi(argv[2]);
		if (lvl < 0 || lvl > 100) {
			fprintf(stderr, "brightness must be 0..100\n");
			rv = 2;
		} else {
			uint8_t b[2] = { 0x11, (uint8_t)lvl };
			rv = feature_set(fd, b, sizeof b) < 0 ? 1 : 0;
			if (!rv)
				printf("brightness = %d\n", lvl);
		}
	} else if (!strcmp(cmd, "led") && argc >= 3) {
		/* The descriptor declares TWO LED-page usages (0x4B, 0x4C) as 2 output bits,
		 * so this is a mask, not a boolean: 0..3 are all valid. */
		int mask;
		if (!strcmp(argv[2], "on"))
			mask = 1;
		else if (!strcmp(argv[2], "off"))
			mask = 0;
		else
			mask = atoi(argv[2]) & 0x03;
		uint8_t b[2] = { 0x04, (uint8_t)mask };
		ssize_t n = write(fd, b, sizeof b); /* output report, plain write */
		if (n != (ssize_t)sizeof b) {
			fprintf(stderr, "write LED report: %s\n", strerror(errno));
			rv = 1;
		} else {
			printf("led mask = %d (bit0=usage 0x4B, bit1=usage 0x4C)\n", mask);
		}
	} else if (!strcmp(cmd, "splash")) {
		uint8_t b[2] = { 0x0f, 0x01 };
		rv = feature_set(fd, b, sizeof b) < 0 ? 1 : 0;
	} else if (!strcmp(cmd, "monitor")) {
		rv = monitor(fd, argc >= 3 && !strcmp(argv[2], "--raw"), path, sizeof path) < 0 ? 1 : 0;
		return rv; /* monitor owns the fd once it may reconnect */
	} else if (!strcmp(cmd, "sensors")) {
		sensors(fd, argc >= 3 && !strcmp(argv[2], "--watch"));
	} else if (!strcmp(cmd, "descriptor")) {
		dump_descriptor(fd);
	} else {
		usage();
		rv = 2;
	}

	close(fd);
	return rv;
}
