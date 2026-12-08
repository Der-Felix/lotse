/* SPDX-License-Identifier: GPL-3.0-or-later */
/* A slim layer over libvncclient for the VNC worker. One connection per
 * process, used from one thread only. */
#ifndef LOTSE_VNC_H
#define LOTSE_VNC_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

/* Largest password that is handed over, with its NUL. */
#define LOTSE_VNC_PASSWORD_MAX 512

/* Largest desktop that is taken; a larger one ends the connection. */
#define LOTSE_VNC_MAX_SIDE 8192

/* What lotse_vnc_poll found. */
#define LOTSE_VNC_POLL_ENDED 1u
#define LOTSE_VNC_POLL_CHANNEL 2u

typedef struct LotseVnc LotseVnc;

typedef struct {
	void* user;
	/* Fills `password` (at most `size` bytes with the NUL) and returns true,
	 * or returns false to give up. Called while connecting. */
	bool (*password)(void* user, char* password, size_t size);
} LotseVncCallbacks;

LotseVnc* lotse_vnc_new(const LotseVncCallbacks* callbacks);
/* Connects and logs in. False on failure; see lotse_vnc_error. */
bool lotse_vnc_connect(LotseVnc* vnc, const char* host, uint16_t port);
/* The last error, empty if there is none. Valid until the next call. */
const char* lotse_vnc_error(const LotseVnc* vnc);
/* The server refused the password. */
bool lotse_vnc_auth_failed(const LotseVnc* vnc);
/* Waits for the server or for `channel` (a file descriptor, on Windows an
 * event handle) and handles what the server sent. */
unsigned lotse_vnc_poll(LotseVnc* vnc, int channel, int timeout_ms);

/* The image: B, G, R, unused for each pixel, rows of `width` pixels. */
const uint8_t* lotse_vnc_pixels(const LotseVnc* vnc, uint32_t* width, uint32_t* height);
/* The part of the image that changed since the last call; false if none. */
bool lotse_vnc_take_damage(LotseVnc* vnc, uint32_t* x, uint32_t* y, uint32_t* w, uint32_t* h);
/* Text that the server put into its clipboard, as it came: UTF-8, or
 * Latin-1 if `latin1` is set. The caller frees it with lotse_vnc_free_text;
 * NULL if there is none. */
char* lotse_vnc_take_text(LotseVnc* vnc, size_t* length, bool* latin1);
void lotse_vnc_free_text(char* text);

void lotse_vnc_key(LotseVnc* vnc, uint32_t keysym, bool down);
void lotse_vnc_pointer(LotseVnc* vnc, uint16_t x, uint16_t y, uint8_t buttons);
/* Our clipboard text, in UTF-8 and in Latin-1 for servers that know only
 * that. */
void lotse_vnc_text(LotseVnc* vnc, const char* utf8, size_t utf8_length, const char* latin1,
                    size_t latin1_length);
/* Asks the server for another size of its desktop, as soon as it can take
 * one; false if the size is not usable. */
bool lotse_vnc_resize(LotseVnc* vnc, uint32_t width, uint32_t height);

void lotse_vnc_free(LotseVnc* vnc);

#endif
