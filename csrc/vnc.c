/* SPDX-License-Identifier: GPL-3.0-or-later */
/* A slim layer over libvncclient; see vnc.h. Everything that comes from the
 * server is checked here before it reaches the Rust side: sizes, lengths and
 * the clipboard text. */
#include "vnc.h"

#ifdef _WIN32
#include <winsock2.h>
#include <windows.h>
/* Not optimised away either. */
#define explicit_bzero(buffer, length) SecureZeroMemory((buffer), (length))
#else
#include <poll.h>
#endif
#ifdef __APPLE__
/* For memset_s, before anything includes string.h. */
#define __STDC_WANT_LIB_EXT1__ 1
#include <string.h>
#define explicit_bzero(buffer, length) memset_s((buffer), (length), 0, (length))
#endif
#include <rfb/rfbclient.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Clipboard text of the server beyond this is dropped. */
#define MAX_TEXT (16 * 1024 * 1024)

struct LotseVnc {
	rfbClient* client;
	LotseVncCallbacks callbacks;
	uint8_t* pixels;
	uint32_t width;
	uint32_t height;
	bool damaged;
	uint32_t x0, y0, x1, y1;
	char* text;
	size_t text_length;
	bool text_latin1;
	/* A password went to libvncclient, and the server accepted it. */
	bool delivered;
	bool succeeded;
	bool too_large;
	/* No security type of the server is one that Lotse allows. */
	bool unsupported;
	/* The size the tab would like, sent once the server can take it. */
	uint32_t wanted_width;
	uint32_t wanted_height;
};

static int tag;
/* One connection per process: the messages of libvncclient go here. */
static char last_error[512];
static char last_log[512];
/* The connection whose messages these are. */
static LotseVnc* current;

static void keep(char* target, const char* format, va_list args)
{
	vsnprintf(target, 512, format, args);
	size_t length = strlen(target);
	while (length > 0 && (target[length - 1] == '\n' || target[length - 1] == '\r')) {
		target[--length] = '\0';
	}
}

#define STARTS_WITH(text, start) (strncmp((text), (start), sizeof(start) - 1) == 0)

/* The formats are constants of libvncclient, never text of the server. */
static void note(const char* format)
{
	if (current == NULL) {
		return;
	}
	if (STARTS_WITH(format, "VNC authentication succeeded")) {
		current->succeeded = true;
	}
	if (STARTS_WITH(format, "Unknown authentication scheme from VNC server")) {
		current->unsupported = true;
	}
}

static void on_error(const char* format, ...)
{
	note(format);
	va_list args;
	va_start(args, format);
	keep(last_error, format, args);
	va_end(args);
}

static void on_log(const char* format, ...)
{
	note(format);
	va_list args;
	va_start(args, format);
	keep(last_log, format, args);
	va_end(args);
}

static LotseVnc* of(rfbClient* client)
{
	return rfbClientGetClientData(client, &tag);
}

static void damage(LotseVnc* vnc, uint32_t x, uint32_t y, uint32_t w, uint32_t h)
{
	if (x >= vnc->width || y >= vnc->height || w == 0 || h == 0) {
		return;
	}
	uint32_t x1 = w > vnc->width - x ? vnc->width : x + w;
	uint32_t y1 = h > vnc->height - y ? vnc->height : y + h;
	if (!vnc->damaged) {
		vnc->x0 = x;
		vnc->y0 = y;
		vnc->x1 = x1;
		vnc->y1 = y1;
		vnc->damaged = true;
		return;
	}
	vnc->x0 = x < vnc->x0 ? x : vnc->x0;
	vnc->y0 = y < vnc->y0 ? y : vnc->y0;
	vnc->x1 = x1 > vnc->x1 ? x1 : vnc->x1;
	vnc->y1 = y1 > vnc->y1 ? y1 : vnc->y1;
}

static rfbBool on_size(rfbClient* client)
{
	LotseVnc* vnc = of(client);
	int width = client->width;
	int height = client->height;
	if (width <= 0 || height <= 0 || width > LOTSE_VNC_MAX_SIDE || height > LOTSE_VNC_MAX_SIDE) {
		vnc->too_large = true;
		return FALSE;
	}
	size_t size = (size_t)width * (size_t)height * 4;
	uint8_t* pixels = calloc(size, 1);
	if (pixels == NULL) {
		return FALSE;
	}
	free(vnc->pixels);
	vnc->pixels = pixels;
	vnc->width = (uint32_t)width;
	vnc->height = (uint32_t)height;
	client->frameBuffer = pixels;
	vnc->damaged = false;
	damage(vnc, 0, 0, vnc->width, vnc->height);
	return TRUE;
}

static void on_update(rfbClient* client, int x, int y, int w, int h)
{
	if (x < 0 || y < 0 || w < 0 || h < 0) {
		return;
	}
	damage(of(client), (uint32_t)x, (uint32_t)y, (uint32_t)w, (uint32_t)h);
}

static char* on_password(rfbClient* client)
{
	LotseVnc* vnc = of(client);
	char* password = calloc(LOTSE_VNC_PASSWORD_MAX, 1);
	if (password == NULL) {
		return NULL;
	}
	if (!vnc->callbacks.password(vnc->callbacks.user, password, LOTSE_VNC_PASSWORD_MAX)) {
		explicit_bzero(password, LOTSE_VNC_PASSWORD_MAX);
		free(password);
		/* libvncclient ends the login at an empty password without sending
		 * anything; NULL would do the same, but older versions did not
		 * check for it. */
		return calloc(1, 1);
	}
	/* VNC authentication uses 8 characters; libvncclient wipes only up to
	 * the NUL before it frees the buffer, so the rest goes here. */
	explicit_bzero(password + 8, LOTSE_VNC_PASSWORD_MAX - 8);
	vnc->delivered = true;
	return password;
}

/* A copy of the text, as it came; the Rust side converts and checks it. */
static void keep_text(rfbClient* client, const char* text, int length, bool latin1)
{
	if (length < 0 || length > MAX_TEXT) {
		return;
	}
	char* copy = malloc((size_t)length + 1);
	if (copy == NULL) {
		return;
	}
	memcpy(copy, text, (size_t)length);
	copy[length] = '\0';
	LotseVnc* vnc = of(client);
	free(vnc->text);
	vnc->text = copy;
	vnc->text_length = (size_t)length;
	vnc->text_latin1 = latin1;
}

/* The classic clipboard message, in Latin-1. */
static void on_latin1(rfbClient* client, const char* text, int length)
{
	keep_text(client, text, length, true);
}

static void on_utf8(rfbClient* client, const char* text, int length)
{
	keep_text(client, text, length, false);
}

LotseVnc* lotse_vnc_new(const LotseVncCallbacks* callbacks)
{
	rfbClientLog = on_log;
	rfbClientErr = on_error;
	LotseVnc* vnc = calloc(1, sizeof(LotseVnc));
	if (vnc == NULL) {
		return NULL;
	}
	vnc->callbacks = *callbacks;
	rfbClient* client = rfbGetClient(8, 3, 4);
	if (client == NULL) {
		free(vnc);
		return NULL;
	}
	/* Only what Lotse can show honestly: no encryption. With TLS
	 * (VeNCrypt), libvncclient would read ahead what poll cannot see, and
	 * the server's certificate would go unchecked (decision 219). */
	static const uint32_t schemes[] = { rfbVncAuth, rfbNoAuth };
	SetClientAuthSchemes(client, schemes, 2);
	/* B, G, R, unused in memory, as the main process shows it. */
	client->format.redShift = 16;
	client->format.greenShift = 8;
	client->format.blueShift = 0;
	client->canHandleNewFBSize = TRUE;
	client->MallocFrameBuffer = on_size;
	client->GotFrameBufferUpdate = on_update;
	client->GetPassword = on_password;
	client->GotXCutText = on_latin1;
	client->GotXCutTextUTF8 = on_utf8;
	rfbClientSetClientData(client, &tag, vnc);
	vnc->client = client;
	current = vnc;
	return vnc;
}

bool lotse_vnc_connect(LotseVnc* vnc, const char* host, uint16_t port)
{
	last_error[0] = '\0';
	last_log[0] = '\0';
	free(vnc->client->serverHost);
	vnc->client->serverHost = strdup(host);
	vnc->client->serverPort = port;
	if (vnc->client->serverHost == NULL) {
		return false;
	}
	if (!rfbInitClient(vnc->client, NULL, NULL)) {
		/* libvncclient has freed the client, but not the image. */
		vnc->client = NULL;
		return false;
	}
	return true;
}

const char* lotse_vnc_error(const LotseVnc* vnc)
{
	if (vnc->too_large) {
		return "the desktop of the server is too large";
	}
	if (vnc->unsupported) {
		return "the server offers no login that Lotse supports: only the VNC password "
		       "or none, without TLS";
	}
	return last_error[0] != '\0' ? last_error : last_log;
}

bool lotse_vnc_auth_failed(const LotseVnc* vnc)
{
	/* A connection lost right after the password counts as refused: the
	 * next attempt asks again instead of trying a stored password. */
	return vnc->delivered && !vnc->succeeded;
}

/* A server that can change its size says so with an ExtendedDesktopSize
 * rectangle, which libvncclient keeps in `screen`; until then a request
 * would be lost. libvncclient does not mark SetDesktopSize as supported
 * then, so `screen` is the sign. */
static void send_wanted_size(LotseVnc* vnc)
{
	if (vnc->wanted_width == 0 || vnc->client->screen.width == 0) {
		return;
	}
	uint32_t width = vnc->wanted_width;
	uint32_t height = vnc->wanted_height;
	vnc->wanted_width = 0;
	vnc->wanted_height = 0;
	if (width == vnc->width && height == vnc->height) {
		return;
	}
	/* Written here: SendExtDesktopSize of libvncclient 0.9.15 garbles the
	 * screen, which TigerVNC refuses as an invalid layout. One screen that
	 * fills the desktop, with the id the server gave it. */
	uint8_t message[8 + 16] = { rfbSetDesktopSize };
	message[2] = (uint8_t)(width >> 8);
	message[3] = (uint8_t)width;
	message[4] = (uint8_t)(height >> 8);
	message[5] = (uint8_t)height;
	message[6] = 1;
	/* Kept by libvncclient as it came, in network order. */
	memcpy(&message[8], &vnc->client->screen.id, 4);
	message[16] = (uint8_t)(width >> 8);
	message[17] = (uint8_t)width;
	message[18] = (uint8_t)(height >> 8);
	message[19] = (uint8_t)height;
	WriteToRFBServer(vnc->client, (const char*)message, sizeof message);
}

static bool handle(LotseVnc* vnc)
{
	if (!HandleRFBServerMessage(vnc->client)) {
		return false;
	}
	/* What libvncclient read ahead is not seen by poll. */
	while (vnc->client->buffered > 0) {
		if (!HandleRFBServerMessage(vnc->client)) {
			return false;
		}
	}
	send_wanted_size(vnc);
	return true;
}

unsigned lotse_vnc_poll(LotseVnc* vnc, int channel, int timeout_ms)
{
	if (vnc->client == NULL) {
		return LOTSE_VNC_POLL_ENDED;
	}
	if (vnc->client->buffered > 0) {
		return handle(vnc) ? 0 : LOTSE_VNC_POLL_ENDED;
	}
#ifdef _WIN32
	/* The channel is an event handle there; the socket gets one of its own
	 * for the time of the wait, and is blocking again afterwards, as
	 * libvncclient expects. */
	WSAEVENT readable = WSACreateEvent();
	if (readable == WSA_INVALID_EVENT) {
		return 0;
	}
	if (WSAEventSelect(vnc->client->sock, readable, FD_READ | FD_CLOSE) != 0) {
		WSACloseEvent(readable);
		return 0;
	}
	HANDLE handles[2] = { readable, (HANDLE)(intptr_t)channel };
	DWORD status = WaitForMultipleObjects(2, handles, FALSE, (DWORD)timeout_ms);
	bool server = WaitForSingleObject(readable, 0) == WAIT_OBJECT_0;
	bool input = WaitForSingleObject(handles[1], 0) == WAIT_OBJECT_0;
	WSAEventSelect(vnc->client->sock, NULL, 0);
	WSACloseEvent(readable);
	u_long blocking = 0;
	ioctlsocket(vnc->client->sock, FIONBIO, &blocking);
	if (status == WAIT_FAILED) {
		return 0;
	}
	unsigned result = 0;
	if (server && !handle(vnc)) {
		result |= LOTSE_VNC_POLL_ENDED;
	}
	if (input) {
		result |= LOTSE_VNC_POLL_CHANNEL;
	}
	return result;
#else
	struct pollfd fds[2] = {
		{ .fd = vnc->client->sock, .events = POLLIN },
		{ .fd = channel, .events = POLLIN },
	};
	if (poll(fds, 2, timeout_ms) < 0) {
		return 0;
	}
	unsigned result = 0;
	if (fds[0].revents & (POLLIN | POLLHUP | POLLERR)) {
		if (!handle(vnc)) {
			result |= LOTSE_VNC_POLL_ENDED;
		}
	}
	if (fds[1].revents & (POLLIN | POLLHUP | POLLERR)) {
		result |= LOTSE_VNC_POLL_CHANNEL;
	}
	return result;
#endif
}

const uint8_t* lotse_vnc_pixels(const LotseVnc* vnc, uint32_t* width, uint32_t* height)
{
	*width = vnc->width;
	*height = vnc->height;
	return vnc->pixels;
}

bool lotse_vnc_take_damage(LotseVnc* vnc, uint32_t* x, uint32_t* y, uint32_t* w, uint32_t* h)
{
	if (!vnc->damaged) {
		return false;
	}
	*x = vnc->x0;
	*y = vnc->y0;
	*w = vnc->x1 - vnc->x0;
	*h = vnc->y1 - vnc->y0;
	vnc->damaged = false;
	return true;
}

char* lotse_vnc_take_text(LotseVnc* vnc, size_t* length, bool* latin1)
{
	char* text = vnc->text;
	*length = vnc->text_length;
	*latin1 = vnc->text_latin1;
	vnc->text = NULL;
	vnc->text_length = 0;
	return text;
}

void lotse_vnc_free_text(char* text)
{
	free(text);
}

void lotse_vnc_key(LotseVnc* vnc, uint32_t keysym, bool down)
{
	if (vnc->client != NULL) {
		SendKeyEvent(vnc->client, keysym, down ? TRUE : FALSE);
	}
}

void lotse_vnc_pointer(LotseVnc* vnc, uint16_t x, uint16_t y, uint8_t buttons)
{
	if (vnc->client != NULL) {
		SendPointerEvent(vnc->client, x, y, buttons);
	}
}

void lotse_vnc_text(LotseVnc* vnc, const char* utf8, size_t utf8_length, const char* latin1,
                    size_t latin1_length)
{
	if (vnc->client == NULL || utf8_length > MAX_TEXT || latin1_length > MAX_TEXT) {
		return;
	}
	/* libvncclient takes a char*, but only reads it. */
	if (!SendClientCutTextUTF8(vnc->client, (char*)utf8, (int)utf8_length)) {
		/* The server knows the classic message only. */
		SendClientCutText(vnc->client, (char*)latin1, (int)latin1_length);
	}
}

bool lotse_vnc_resize(LotseVnc* vnc, uint32_t width, uint32_t height)
{
	if (vnc->client == NULL || width == 0 || height == 0 || width > LOTSE_VNC_MAX_SIDE ||
	    height > LOTSE_VNC_MAX_SIDE) {
		return false;
	}
	vnc->wanted_width = width;
	vnc->wanted_height = height;
	send_wanted_size(vnc);
	return true;
}

void lotse_vnc_free(LotseVnc* vnc)
{
	if (vnc == NULL) {
		return;
	}
	if (vnc->client != NULL) {
		/* Does not free the image, which is ours. */
		rfbClientCleanup(vnc->client);
	}
	free(vnc->pixels);
	free(vnc->text);
	if (current == vnc) {
		current = NULL;
	}
	free(vnc);
}
