/* SPDX-License-Identifier: GPL-3.0-or-later */
/* Passwords in the Secret Service (GNOME keyring) through libsecret. */
#include "keyring.h"

#include <libsecret/secret.h>
#include <stdio.h>
#include <string.h>

/* One schema per service, so that an FTP password never answers for RDP. */
static const SecretSchema* schema(int service)
{
	static const SecretSchema rdp = {
		.name = "io.github.der_felix.lotse.Rdp",
		.flags = SECRET_SCHEMA_NONE,
		.attributes = { { "host", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { "port", SECRET_SCHEMA_ATTRIBUTE_INTEGER },
		                { "user", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { "domain", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { NULL, 0 } },
	};
	static const SecretSchema ftp = {
		.name = "io.github.der_felix.lotse.Ftp",
		.flags = SECRET_SCHEMA_NONE,
		.attributes = { { "host", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { "port", SECRET_SCHEMA_ATTRIBUTE_INTEGER },
		                { "user", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { "domain", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { NULL, 0 } },
	};
	static const SecretSchema vnc = {
		.name = "io.github.der_felix.lotse.Vnc",
		.flags = SECRET_SCHEMA_NONE,
		.attributes = { { "host", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { "port", SECRET_SCHEMA_ATTRIBUTE_INTEGER },
		                { "user", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { "domain", SECRET_SCHEMA_ATTRIBUTE_STRING },
		                { NULL, 0 } },
	};
	switch (service) {
	case LOTSE_KEYRING_FTP:
		return &ftp;
	case LOTSE_KEYRING_VNC:
		return &vnc;
	default:
		return &rdp;
	}
}

int lotse_keyring_lookup(int service, const char* host, uint16_t port, const char* user,
                         const char* domain, char* password, size_t size)
{
	GError* error = NULL;
	gchar* found =
	    secret_password_lookup_nonpageable_sync(schema(service), NULL, &error, "host", host, "port",
	                                            (int)port, "user", user, "domain", domain, NULL);
	if (error)
	{
		g_error_free(error);
		return -1;
	}
	if (!found)
		return 1;
	const size_t length = strlen(found);
	const bool fits = length < size;
	if (fits)
		memcpy(password, found, length + 1);
	secret_password_free(found);
	return fits ? 0 : -1;
}

bool lotse_keyring_store(int service, const char* label, const char* host, uint16_t port,
                         const char* user, const char* domain, const char* password)
{
	GError* error = NULL;
	const gboolean ok = secret_password_store_sync(
	    schema(service), SECRET_COLLECTION_DEFAULT, label, password, NULL, &error, "host", host, "port",
	    (int)port, "user", user, "domain", domain, NULL);
	g_clear_error(&error);
	return ok;
}
