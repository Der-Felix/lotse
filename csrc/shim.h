/* SPDX-License-Identifier: GPL-3.0-or-later */
/* Narrow interface between the Rust worker and libfreerdp3. All strings are
 * UTF-8 and NUL-terminated. */
#ifndef LOTSE_SHIM_H
#define LOTSE_SHIM_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef struct lotse_rdp lotse_rdp;

/* Buffers the password callback fills in. The shim wipes them afterwards. */
#define LOTSE_CREDENTIAL_MAX 512

typedef struct
{
	char user[LOTSE_CREDENTIAL_MAX];
	char domain[LOTSE_CREDENTIAL_MAX];
	char password[LOTSE_CREDENTIAL_MAX];
} lotse_credentials;

/* These callbacks run on the thread that calls lotse_rdp_connect() or
 * lotse_rdp_poll(). The image changes on FreeRDP's channel threads as well;
 * that is why it is not reported by callbacks but fetched under a lock. */
typedef struct
{
	void* user;
	/* Decides about a certificate; blocks until there is an answer. */
	bool (*verify)(void* user, const char* host, uint16_t port, const char* fingerprint,
	               const char* subject, const char* issuer);
	/* Asks for credentials; blocks until there is an answer. The structure is
	 * pre-filled with the user and domain known so far. */
	bool (*credentials)(void* user, lotse_credentials* credentials);
} lotse_callbacks;

/* How the image is to be decoded. Anything else is treated as CPU. */
#define LOTSE_DECODE_AUTO 0 /* with the graphics hardware if FreeRDP can */
#define LOTSE_DECODE_GPU 1
#define LOTSE_DECODE_CPU 2

/* Anything else is treated as off. */
#define LOTSE_CLIP_MODE_OFF 0
#define LOTSE_CLIP_MODE_FROM_SERVER 1
#define LOTSE_CLIP_MODE_BOTH 2

typedef struct
{
	const char* host;
	uint16_t port;
	const char* user;   /* may be empty */
	const char* domain; /* may be empty */
	uint32_t width;
	uint32_t height;
	uint32_t scale;  /* per cent */
	uint32_t layout; /* Windows keyboard layout, 0 for the server default */
	uint32_t clipboard; /* LOTSE_CLIP_MODE_* */
	uint32_t decode;    /* LOTSE_DECODE_* */
	/* NULL, or the host that the certificate belongs to when `host` is the
	 * local end of an SSH gateway. Then no redirection is followed. */
	const char* name;
} lotse_params;

/* Result of lotse_rdp_poll(). */
#define LOTSE_POLL_CHANNEL 1 /* the channel is readable */
#define LOTSE_POLL_ENDED 2   /* the connection is over */

lotse_rdp* lotse_rdp_new(const lotse_params* params, const lotse_callbacks* callbacks);
/* Blocks until the connection is up (true) or has failed. */
bool lotse_rdp_connect(lotse_rdp* rdp);
/* What the system waits for: on Unix a file descriptor, on Windows an event
 * handle. */
typedef intptr_t lotse_wait;
/* Waits for network traffic or input on `channel` and processes the former. */
uint32_t lotse_rdp_poll(lotse_rdp* rdp, lotse_wait channel, uint32_t timeout_ms);

#define LOTSE_MAX_DAMAGE 64

typedef struct
{
	uint32_t x, y, width, height;
} lotse_rect;

typedef struct
{
	const uint8_t* pixels; /* BGRX; NULL if there is no image */
	uint32_t width, height, stride;
	/* What changed since the last call; all of it inside the image. */
	uint32_t count;
	lotse_rect damage[LOTSE_MAX_DAMAGE];
} lotse_frame;

/* Locks the image and describes it. Until lotse_rdp_unlock(), which must
 * always follow on the same thread, nobody else changes or frees the pixels. */
void lotse_rdp_lock(lotse_rdp* rdp, lotse_frame* frame);
void lotse_rdp_unlock(lotse_rdp* rdp);
/* Why connecting or the connection failed; "" if it ended regularly. */
const char* lotse_rdp_error(lotse_rdp* rdp);
/* Whether the last error means that the credentials were refused. */
bool lotse_rdp_auth_failed(lotse_rdp* rdp);
void lotse_rdp_free(lotse_rdp* rdp);

/* Asks the server for another desktop size, as soon as it allows that. */
void lotse_rdp_resize(lotse_rdp* rdp, uint32_t width, uint32_t height, uint32_t scale);
/* Whether the server supports changing the size. */
bool lotse_rdp_dynamic(lotse_rdp* rdp);
/* Whether FreeRDP was set up to decode with the graphics hardware. It only does
 * that for H.264, falls back to the CPU by itself and does not say so. */
bool lotse_rdp_hardware(lotse_rdp* rdp);

/* Clipboard: text and pictures. Only format lists are exchanged at first; the
 * data follows when one side pastes. Text is UTF-16LE and a picture is a
 * CF_DIB, as the protocol has them. */
#define LOTSE_CLIP_READY 1          /* the channel works; offer again */
#define LOTSE_CLIP_REMOTE_TEXT 2    /* the server offers text */
#define LOTSE_CLIP_REMOTE_OTHER 4   /* the server offers nothing we take */
#define LOTSE_CLIP_REQUEST 8        /* the server wants our text */
#define LOTSE_CLIP_DATA 16          /* an answer has arrived, see below */
#define LOTSE_CLIP_REMOTE_IMAGE 32  /* the server offers a picture */
#define LOTSE_CLIP_REQUEST_IMAGE 64 /* the server wants our picture */
#define LOTSE_CLIP_REQUEST_FILES 128 /* the server pastes our files */
#define LOTSE_CLIP_MAX (16u * 1024 * 1024)
#define LOTSE_CLIP_IMAGE_MAX (64u * 1024 * 1024 + 4096)
/* Kinds of content. */
#define LOTSE_KIND_TEXT 1
#define LOTSE_KIND_IMAGE 2
#define LOTSE_KIND_FILES 4
/* Returns and clears the events. */
uint32_t lotse_rdp_clip_events(lotse_rdp* rdp);
/* Tells the server what we have: LOTSE_KIND_* or'ed. */
void lotse_rdp_clip_offer(lotse_rdp* rdp, uint32_t kinds);
/* Asks the server for its text or picture. False if that is not possible. */
bool lotse_rdp_clip_request(lotse_rdp* rdp, uint32_t kind);
/* Answers a request of the server. NULL: there is nothing. */
void lotse_rdp_clip_answer(lotse_rdp* rdp, const uint8_t* data, uint32_t size);
/* Answers LOTSE_CLIP_REQUEST_FILES with the local files as text/uri-list
 * (UTF-8, file URIs, one per line); NULL or size 0 refuses. The server then
 * reads these files, and the files in these folders, until the next call:
 * NULL without a request only ends that. */
void lotse_rdp_clip_answer_files(lotse_rdp* rdp, const uint8_t* uris, uint32_t size);
/* Takes the server's answer and says in `kind` what it was asked for: at most LOTSE_CLIP_MAX bytes of text or LOTSE_CLIP_IMAGE_MAX of a
 * picture. NULL if it has none or refused. Free with lotse_rdp_clip_free(). */
uint8_t* lotse_rdp_clip_take(lotse_rdp* rdp, uint32_t* size, uint32_t* kind);
void lotse_rdp_clip_free(uint8_t* data);

/* Input. Keycodes are X11/XKB keycodes (evdev + 8). */
void lotse_rdp_key(lotse_rdp* rdp, uint32_t keycode, bool pressed);
/* Types UTF-16 text as Unicode key events; where the server takes none,
 * the letters a to z as the keys of a US layout. */
void lotse_rdp_type(lotse_rdp* rdp, const uint16_t* units, size_t count);
void lotse_rdp_move(lotse_rdp* rdp, uint16_t x, uint16_t y);
/* Buttons: 1 left, 2 right, 3 middle, 4 back, 5 forward. */
void lotse_rdp_button(lotse_rdp* rdp, uint8_t button, bool pressed, uint16_t x, uint16_t y);
/* Wheel movement, in 1/120 notch; positive is right and up. */
void lotse_rdp_wheel(lotse_rdp* rdp, int dx, int dy, uint16_t x, uint16_t y);
/* State of the lock keys. */
void lotse_rdp_locks(lotse_rdp* rdp, bool scroll, bool num, bool caps);

#endif
