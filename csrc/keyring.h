/* SPDX-License-Identifier: GPL-3.0-or-later */
/* Passwords in the Secret Service. All strings are UTF-8 and NUL-terminated. */
#ifndef LOTSE_KEYRING_H
#define LOTSE_KEYRING_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

/* Which passwords: those of RDP, FTP or VNC servers. */
#define LOTSE_KEYRING_RDP 0
#define LOTSE_KEYRING_FTP 1
#define LOTSE_KEYRING_VNC 2

/* Called by the main process on a worker thread. Blocking. */
/* 0: found, 1: not found, -1: error. `password` gets at most `size` bytes. */
int lotse_keyring_lookup(int service, const char* host, uint16_t port, const char* user,
                         const char* domain, char* password, size_t size);
bool lotse_keyring_store(int service, const char* label, const char* host, uint16_t port,
                         const char* user, const char* domain, const char* password);

#endif
