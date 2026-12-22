/* SPDX-License-Identifier: GPL-3.0-or-later */
/* See shim.h. FreeRDP paints on the thread that polls and on the threads of
 * its channels. At the end of each paint, what changed is copied to an image of
 * our own. That copy is all the two sides share, and `lock` protects it; the
 * lock is never held while FreeRDP runs. */
#include "shim.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#ifdef __APPLE__
#include <fcntl.h>
#endif

#include <freerdp/config.h>

#include <freerdp/client.h>
#include <freerdp/client/channels.h>
#include <freerdp/channels/cliprdr.h>
#include <freerdp/channels/disp.h>
#include <freerdp/client/cliprdr.h>
#include <freerdp/utils/cliprdr_utils.h>
#include <winpr/clipboard.h>
#include <freerdp/client/cmdline.h>
#include <freerdp/client/disp.h>
#include <freerdp/crypto/certificate.h>
#include <freerdp/error.h>
#include <freerdp/freerdp.h>
#include <freerdp/gdi/gdi.h>
#include <freerdp/input.h>
#include <winpr/input.h>
#include <winpr/synch.h>
#include <winpr/sysinfo.h>
#include <winpr/wlog.h>

#define MAX_HANDLES MAXIMUM_WAIT_OBJECTS

typedef struct
{
	rdpClientContext common; /* must be first */
	lotse_rdp* rdp;
} shim_context;

struct lotse_rdp
{
	shim_context* context;
	lotse_callbacks callbacks;
	char error[512];
	bool auth_failed;
	bool refused; /* the user declined the certificate or the password */
	bool attempted;
	bool connected;
	bool tunneled;          /* through an SSH gateway: see lotse_params.name */
	bool redirect_refused;

	/* Protects the display control channel, which comes and goes on FreeRDP's
	 * threads. Never taken together with `lock`. */
	CRITICAL_SECTION disp_lock;
	DispClientContext* disp;
	bool disp_ready; /* the server has sent its limits */
	bool resize_due;
	uint32_t want_width, want_height, want_scale;
	uint64_t max_area;

	/* Protects the clipboard channel in the same way. */
	CRITICAL_SECTION clip_lock;
	uint32_t clip_mode; /* LOTSE_CLIP_MODE_*, never changes */
	CliprdrClientContext* clip;
	/* Files for the server's paste (GitHub issue 50). WinPR's clipboard
	 * makes their list from a text/uri-list and reads them for the server's
	 * requests of their contents. Not FreeRDP's CliprdrFileContext: built
	 * with FUSE, that mounts a file system for every session. */
	wClipboard* clip_system;
	UINT32 file_format;  /* FileGroupDescriptorW in clip_system; 0 if none */
	UINT32 uri_format;   /* text/uri-list in clip_system */
	UINT32 remote_flags; /* the server's general clipboard flags */
	bool files_listed;   /* the server has a list, whose contents it may read */
	bool file_answered;  /* a file contents request got its answer */
	bool clip_ready;
	uint32_t clip_events;
	uint32_t clip_wanted; /* requests of the server without an answer */
	bool clip_wanted_files; /* that request is one for files */
	uint32_t clip_asked;  /* requests of ours without an answer */
	uint32_t clip_kind;   /* what the newest of them asked for */
	uint32_t clip_skip;   /* answers to requests that were given up */
	uint64_t clip_last;   /* when the newest request was made, in ms */
	uint32_t clip_answer; /* what the answer in clip_data was asked as */
	bool hardware;        /* H.264 with FreeRDP's hardware decoder */
	uint8_t* clip_data;
	uint32_t clip_size;

	/* Protects everything below. */
	CRITICAL_SECTION lock;
	HANDLE changed; /* set when there is new damage */
#ifdef __APPLE__
	HANDLE channel; /* see channel_event */
#endif
	uint8_t* image; /* width * height pixels without padding */
	uint32_t width, height;
	uint32_t count;
	lotse_rect damage[LOTSE_MAX_DAMAGE];
};

static void wipe(void* data, size_t size)
{
	volatile unsigned char* p = data;
	while (size--)
		*p++ = 0;
}

static lotse_rdp* rdp_of(rdpContext* context)
{
	return ((shim_context*)context)->rdp;
}

static int verify_x509(freerdp* instance, const BYTE* data, size_t length, const char* hostname,
                       UINT16 port, DWORD flags)
{
	(void)flags;
	lotse_rdp* rdp = rdp_of(instance->context);
	int result = 0;
	char* pem = calloc(1, length + 1);
	if (!pem)
		return 0;
	memcpy(pem, data, length);
	rdpCertificate* certificate = freerdp_certificate_new_from_pem(pem);
	if (certificate)
	{
		char* fingerprint = freerdp_certificate_get_fingerprint_by_hash(certificate, "sha256");
		char* subject = freerdp_certificate_get_subject(certificate);
		char* issuer = freerdp_certificate_get_issuer(certificate);
		if (fingerprint)
		{
			if (rdp->callbacks.verify(rdp->callbacks.user, hostname, port, fingerprint,
			                          subject ? subject : "", issuer ? issuer : ""))
				result = 2; /* this session only: Lotse stores certificates itself */
			else
				rdp->refused = true;
		}
		free(fingerprint);
		free(subject);
		free(issuer);
		freerdp_certificate_free(certificate);
	}
	free(pem);
	return result;
}

static bool replace(char** target, const char* value)
{
	char* copy = strdup(value);
	if (!copy)
		return false;
	if (*target)
		wipe(*target, strlen(*target));
	free(*target);
	*target = copy;
	return true;
}

static BOOL authenticate(freerdp* instance, char** username, char** password, char** domain,
                         rdp_auth_reason reason)
{
	lotse_rdp* rdp = rdp_of(instance->context);
	/* Passwords are only given to NLA, never to a plain TLS or RDP logon, a
	 * gateway or a smartcard. */
	if (reason != AUTH_NLA)
		return FALSE;

	lotse_credentials credentials;
	memset(&credentials, 0, sizeof(credentials));
	snprintf(credentials.user, sizeof(credentials.user), "%s", *username ? *username : "");
	snprintf(credentials.domain, sizeof(credentials.domain), "%s", *domain ? *domain : "");
	BOOL ok = FALSE;
	if (rdp->callbacks.credentials(rdp->callbacks.user, &credentials))
		ok = replace(username, credentials.user) && replace(domain, credentials.domain) &&
		     replace(password, credentials.password);
	else
		rdp->refused = true;
	wipe(&credentials, sizeof(credentials));
	return ok;
}

static void forget_password(freerdp* instance)
{
	rdpSettings* settings = instance->context->settings;
	char* password = freerdp_settings_get_string_writable(settings, FreeRDP_Password);
	if (password)
		wipe(password, strlen(password));
	freerdp_settings_set_string(settings, FreeRDP_Password, NULL);
}

static void add_damage(lotse_rdp* rdp, uint32_t x, uint32_t y, uint32_t width, uint32_t height)
{
	lotse_rect rect = { x, y, width, height };
	if (rdp->count == LOTSE_MAX_DAMAGE)
	{
		/* Too many: one rectangle around all of them. */
		uint32_t right = x + width;
		uint32_t bottom = y + height;
		for (uint32_t i = 0; i < rdp->count; i++)
		{
			const lotse_rect* r = &rdp->damage[i];
			rect.x = r->x < rect.x ? r->x : rect.x;
			rect.y = r->y < rect.y ? r->y : rect.y;
			right = r->x + r->width > right ? r->x + r->width : right;
			bottom = r->y + r->height > bottom ? r->y + r->height : bottom;
		}
		rect.width = right - rect.x;
		rect.height = bottom - rect.y;
		rdp->count = 0;
	}
	rdp->damage[rdp->count++] = rect;
	(void)SetEvent(rdp->changed);
}

/* Copies a rectangle from FreeRDP's image to ours. Lock held, rect inside. */
static void copy_rect(lotse_rdp* rdp, const rdpGdi* gdi, const lotse_rect* r)
{
	const size_t row = (size_t)rdp->width * 4;
	for (uint32_t y = r->y; y < r->y + r->height; y++)
		memcpy(rdp->image + y * row + (size_t)r->x * 4,
		       gdi->primary_buffer + (size_t)y * gdi->stride + (size_t)r->x * 4,
		       (size_t)r->width * 4);
}

/* Adapts our image to FreeRDP's size and copies all of it. Runs on the thread
 * that paints. Sizes are limited, because the server chooses them. */
static bool replace_image(lotse_rdp* rdp, const rdpGdi* gdi)
{
	if (gdi->width <= 0 || gdi->height <= 0 || gdi->width > 8192 || gdi->height > 8192 ||
	    !gdi->primary_buffer || gdi->stride < (UINT32)gdi->width * 4)
		return false;
	const lotse_rect all = { 0, 0, (uint32_t)gdi->width, (uint32_t)gdi->height };
	uint8_t* image = malloc((size_t)all.width * all.height * 4);
	if (!image)
		return false;
	EnterCriticalSection(&rdp->lock);
	free(rdp->image);
	rdp->image = image;
	rdp->width = all.width;
	rdp->height = all.height;
	rdp->count = 0;
	copy_rect(rdp, gdi, &all);
	add_damage(rdp, 0, 0, all.width, all.height);
	LeaveCriticalSection(&rdp->lock);
	return true;
}

static void set_clip(lotse_rdp* rdp, CliprdrClientContext* clip);

/* NLA or nothing: no fallback that would show the password to a server before
 * it has been authenticated. */
static bool force_nla(rdpSettings* s)
{
	return freerdp_settings_set_bool(s, FreeRDP_NlaSecurity, TRUE) &&
	       freerdp_settings_set_bool(s, FreeRDP_TlsSecurity, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_RdpSecurity, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_ExtSecurity, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_AadSecurity, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_RdstlsSecurity, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_RemoteCredentialGuard, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_RestrictedAdminModeRequired, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_GatewayEnabled, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_VmConnectMode, FALSE);
}

/* The server sends us to another one. FreeRDP would trust a certificate that
 * the redirecting server names or that was accepted before, reuse the password,
 * and enable RDSTLS if the server says so. None of that may happen: each host
 * goes through the certificate callback, NLA and a login of its own. */
static BOOL redirect(freerdp* instance)
{
	rdpSettings* s = instance->context->settings;
	lotse_rdp* rdp = rdp_of(instance->context);
	EnterCriticalSection(&rdp->disp_lock);
	rdp->disp = NULL;
	rdp->disp_ready = false;
	LeaveCriticalSection(&rdp->disp_lock);
	set_clip(rdp, NULL);
	forget_password(instance);
	if (!freerdp_settings_set_string(s, FreeRDP_RedirectionAcceptedCert, NULL) ||
	    !freerdp_settings_set_uint32(s, FreeRDP_RedirectionAcceptedCertLength, 0) ||
	    !freerdp_settings_set_string(s, FreeRDP_AcceptedCert, NULL) ||
	    !freerdp_settings_set_uint32(s, FreeRDP_AcceptedCertLength, 0) ||
	    !freerdp_settings_set_string(s, FreeRDP_CertificateAcceptedFingerprints, NULL) ||
	    !force_nla(s))
		return FALSE;
	/* Another host is not at the end of the SSH gateway: FreeRDP would
	 * connect to it directly. */
	if (rdp->tunneled)
	{
		rdp->redirect_refused = true;
		snprintf(rdp->error, sizeof(rdp->error), "%s",
		         "the server sends the client to another host, which the SSH gateway "
		         "does not lead to");
		return FALSE;
	}
	const char* host = freerdp_settings_get_string(s, FreeRDP_ServerHostname);
	/* A local socket or a command is not a host. */
	return host && host[0] != '/' && host[0] != '|' && !strstr(host, "://");
}

static BOOL begin_paint(rdpContext* context)
{
	HGDI_WND window = context->gdi->primary->hdc->hwnd;
	window->invalid->null = TRUE;
	window->ninvalid = 0;
	return TRUE;
}

static BOOL end_paint(rdpContext* context)
{
	lotse_rdp* rdp = rdp_of(context);
	/* FreeRDP calls this without a lock while it resizes. Lock order: FreeRDP's
	 * update lock, then ours. */
	rdp_update_lock(context->update);
	const rdpGdi* gdi = context->gdi;
	if (!gdi || !gdi->primary)
	{
		rdp_update_unlock(context->update);
		return FALSE;
	}
	HGDI_WND window = gdi->primary->hdc->hwnd;
	if ((uint32_t)gdi->width != rdp->width || (uint32_t)gdi->height != rdp->height)
	{
		/* FreeRDP has resized without telling us. */
		if (!replace_image(rdp, gdi))
		{
			rdp_update_unlock(context->update);
			return FALSE;
		}
	}
	EnterCriticalSection(&rdp->lock);
	const INT32 max_w = (INT32)rdp->width;
	const INT32 max_h = (INT32)rdp->height;
	for (INT32 i = 0; !window->invalid->null && i < window->ninvalid; i++)
	{
		const GDI_RGN* r = &window->cinvalid[i];
		const INT32 left = r->x < 0 ? 0 : r->x;
		const INT32 top = r->y < 0 ? 0 : r->y;
		/* 64 bits: the server chooses these numbers. */
		const INT64 right = (INT64)r->x + r->w > max_w ? max_w : (INT64)r->x + r->w;
		const INT64 bottom = (INT64)r->y + r->h > max_h ? max_h : (INT64)r->y + r->h;
		if (right > left && bottom > top)
		{
			const lotse_rect rect = { (uint32_t)left, (uint32_t)top, (uint32_t)(right - left),
				                      (uint32_t)(bottom - top) };
			copy_rect(rdp, gdi, &rect);
			add_damage(rdp, rect.x, rect.y, rect.width, rect.height);
		}
	}
	LeaveCriticalSection(&rdp->lock);
	window->invalid->null = TRUE;
	window->ninvalid = 0;
	rdp_update_unlock(context->update);
	return TRUE;
}

static BOOL desktop_resize(rdpContext* context)
{
	lotse_rdp* rdp = rdp_of(context);
	const UINT32 width = freerdp_settings_get_uint32(context->settings, FreeRDP_DesktopWidth);
	const UINT32 height = freerdp_settings_get_uint32(context->settings, FreeRDP_DesktopHeight);
	rdp_update_lock(context->update);
	const BOOL ok =
	    gdi_resize(context->gdi, width, height) && replace_image(rdp, context->gdi);
	rdp_update_unlock(context->update);
	return ok;
}

static UINT disp_caps(DispClientContext* disp, UINT32 monitors, UINT32 factor_a, UINT32 factor_b)
{
	lotse_rdp* rdp = disp->custom;
	EnterCriticalSection(&rdp->disp_lock);
	/* No overflow: the factors are limited to what makes sense. */
	rdp->max_area = (uint64_t)(monitors > 16 ? 16 : monitors) *
	                (factor_a > 32768 ? 32768 : factor_a) *
	                (factor_b > 32768 ? 32768 : factor_b);
	/* A server that was entered anew does not know our size. */
	rdp->resize_due = rdp->want_width != 0;
	rdp->disp_ready = monitors > 0;
	LeaveCriticalSection(&rdp->disp_lock);
	(void)SetEvent(rdp->changed);
	return CHANNEL_RC_OK;
}

/* Sends the wanted size. Runs on the thread that polls. */
static void send_layout(lotse_rdp* rdp)
{
	EnterCriticalSection(&rdp->disp_lock);
	const uint64_t area = (uint64_t)rdp->want_width * rdp->want_height;
	if (rdp->disp && rdp->disp_ready && rdp->resize_due)
	{
		rdp->resize_due = false;
		if (area <= rdp->max_area)
		{
			DISPLAY_CONTROL_MONITOR_LAYOUT layout;
			memset(&layout, 0, sizeof(layout));
			layout.Flags = DISPLAY_CONTROL_MONITOR_PRIMARY;
			layout.Width = rdp->want_width;
			layout.Height = rdp->want_height;
			layout.Orientation = ORIENTATION_LANDSCAPE;
			layout.DesktopScaleFactor = rdp->want_scale;
			layout.DeviceScaleFactor = 100;
			(void)rdp->disp->SendMonitorLayout(rdp->disp, 1, &layout);
		}
	}
	LeaveCriticalSection(&rdp->disp_lock);
}

static void clip_event(lotse_rdp* rdp, uint32_t event)
{
	rdp->clip_events |= event;
	(void)SetEvent(rdp->changed);
}

static char file_format_name[] = "FileGroupDescriptorW";

/* Whether the server takes files and they can be described to it. */
static bool files_possible(lotse_rdp* rdp)
{
	return rdp->clip_mode == LOTSE_CLIP_MODE_BOTH && rdp->file_format != 0 &&
	       (rdp->remote_flags & CB_STREAM_FILECLIP_ENABLED);
}

/* The flags for files that both sides have. */
static UINT32 file_flags(lotse_rdp* rdp)
{
	if (!files_possible(rdp))
		return 0;
	return CB_STREAM_FILECLIP_ENABLED | CB_FILECLIP_NO_FILE_PATHS |
	       (rdp->remote_flags & CB_HUGE_FILE_SUPPORT_ENABLED);
}

static UINT send_offer(lotse_rdp* rdp, CliprdrClientContext* clip, uint32_t kinds)
{
	CLIPRDR_FORMAT formats[3];
	memset(formats, 0, sizeof(formats));
	CLIPRDR_FORMAT_LIST list;
	memset(&list, 0, sizeof(list));
	list.common.msgType = CB_FORMAT_LIST;
	if (kinds & LOTSE_KIND_TEXT)
		formats[list.numFormats++].formatId = CF_UNICODETEXT;
	if (kinds & LOTSE_KIND_IMAGE)
		formats[list.numFormats++].formatId = CF_DIB;
	if ((kinds & LOTSE_KIND_FILES) && files_possible(rdp))
	{
		formats[list.numFormats].formatId = rdp->file_format;
		formats[list.numFormats++].formatName = file_format_name;
	}
	list.formats = formats;
	return clip->ClientFormatList(clip, &list);
}

static UINT clip_monitor_ready(CliprdrClientContext* clip, const CLIPRDR_MONITOR_READY* ready)
{
	(void)ready;
	lotse_rdp* rdp = clip->custom;
	CLIPRDR_GENERAL_CAPABILITY_SET general;
	memset(&general, 0, sizeof(general));
	general.capabilitySetType = CB_CAPSTYPE_GENERAL;
	general.capabilitySetLength = CB_CAPSTYPE_GENERAL_LEN;
	general.version = CB_CAPS_VERSION_2;
	general.generalFlags = CB_USE_LONG_FORMAT_NAMES;
	/* Streams of files, if the server has them too (its capabilities came
	 * before this). */
	general.generalFlags |= file_flags(rdp);
	CLIPRDR_CAPABILITIES capabilities;
	memset(&capabilities, 0, sizeof(capabilities));
	capabilities.cCapabilitiesSets = 1;
	capabilities.capabilitySets = (CLIPRDR_CAPABILITY_SET*)&general;
	UINT rc = clip->ClientCapabilities(clip, &capabilities);
	if (rc == CHANNEL_RC_OK)
		rc = send_offer(rdp, clip, 0); /* completes the sequence */
	EnterCriticalSection(&rdp->clip_lock);
	rdp->clip_ready = rc == CHANNEL_RC_OK;
	if (rdp->clip_ready)
		clip_event(rdp, LOTSE_CLIP_READY);
	LeaveCriticalSection(&rdp->clip_lock);
	return rc;
}

static UINT clip_server_formats(CliprdrClientContext* clip, const CLIPRDR_FORMAT_LIST* list)
{
	lotse_rdp* rdp = clip->custom;
	uint32_t offered = 0;
	for (UINT32 i = 0; i < list->numFormats; i++)
	{
		if (list->formats[i].formatId == CF_UNICODETEXT)
			offered |= LOTSE_CLIP_REMOTE_TEXT;
		if (list->formats[i].formatId == CF_DIB)
			offered |= LOTSE_CLIP_REMOTE_IMAGE;
	}
	EnterCriticalSection(&rdp->clip_lock);
	rdp->clip_events &= ~(uint32_t)(LOTSE_CLIP_REMOTE_TEXT | LOTSE_CLIP_REMOTE_IMAGE |
	                                LOTSE_CLIP_REMOTE_OTHER);
	clip_event(rdp, offered ? offered : LOTSE_CLIP_REMOTE_OTHER);
	if (rdp->clip_asked)
	{
		/* The server has moved on; answers it still owes are not waited for,
		 * and not taken for answers to later requests. */
		rdp->clip_skip += rdp->clip_asked;
		rdp->clip_asked = 0;
		free(rdp->clip_data);
		rdp->clip_data = NULL;
		rdp->clip_size = 0;
		rdp->clip_answer = rdp->clip_kind;
		clip_event(rdp, LOTSE_CLIP_DATA);
	}
	LeaveCriticalSection(&rdp->clip_lock);
	CLIPRDR_FORMAT_LIST_RESPONSE response;
	memset(&response, 0, sizeof(response));
	response.common.msgType = CB_FORMAT_LIST_RESPONSE;
	response.common.msgFlags = CB_RESPONSE_OK;
	return clip->ClientFormatListResponse(clip, &response);
}

static UINT send_data(CliprdrClientContext* clip, const uint8_t* data, uint32_t size)
{
	CLIPRDR_FORMAT_DATA_RESPONSE response;
	memset(&response, 0, sizeof(response));
	response.common.msgType = CB_FORMAT_DATA_RESPONSE;
	response.common.msgFlags = data ? CB_RESPONSE_OK : CB_RESPONSE_FAIL;
	response.common.dataLen = data ? size : 0;
	response.requestedFormatData = data;
	return clip->ClientFormatDataResponse(clip, &response);
}

static UINT clip_server_request(CliprdrClientContext* clip,
                                const CLIPRDR_FORMAT_DATA_REQUEST* request)
{
	lotse_rdp* rdp = clip->custom;
	const UINT32 format = request->requestedFormatId;
	const bool files = format == rdp->file_format && files_possible(rdp);
	if ((format != CF_UNICODETEXT && format != CF_DIB && !files) ||
	    rdp->clip_mode != LOTSE_CLIP_MODE_BOTH)
		return send_data(clip, NULL, 0);
	EnterCriticalSection(&rdp->clip_lock);
	/* A server that keeps asking gets one answer at a time. */
	const bool first = rdp->clip_wanted == 0;
	if (first)
	{
		rdp->clip_wanted = 1;
		rdp->clip_wanted_files = files;
		clip_event(rdp, files                ? LOTSE_CLIP_REQUEST_FILES
		                : format == CF_DIB ? LOTSE_CLIP_REQUEST_IMAGE
		                                   : LOTSE_CLIP_REQUEST);
	}
	LeaveCriticalSection(&rdp->clip_lock);
	return first ? CHANNEL_RC_OK : send_data(clip, NULL, 0);
}

static UINT clip_server_data(CliprdrClientContext* clip,
                             const CLIPRDR_FORMAT_DATA_RESPONSE* response)
{
	lotse_rdp* rdp = clip->custom;
	const uint32_t size = response->common.dataLen;
	uint8_t* data = NULL;
	/* Copied before the lock is taken; whether it is wanted shows there. */
	if ((response->common.msgFlags & CB_RESPONSE_OK) && response->requestedFormatData && size > 0 &&
	    size <= LOTSE_CLIP_IMAGE_MAX)
	{
		data = malloc(size);
		if (data)
			memcpy(data, response->requestedFormatData, size);
	}
	EnterCriticalSection(&rdp->clip_lock);
	if (rdp->clip_skip > 0)
	{
		/* The answer to a request that was given up. */
		rdp->clip_skip--;
	}
	else if (rdp->clip_asked > 0 && --rdp->clip_asked == 0)
	{
		/* Only the newest request counts; answers come in order. */
		const uint32_t most =
		    rdp->clip_kind == LOTSE_KIND_IMAGE ? LOTSE_CLIP_IMAGE_MAX : LOTSE_CLIP_MAX;
		free(rdp->clip_data);
		rdp->clip_data = size <= most ? data : NULL;
		rdp->clip_size = rdp->clip_data ? size : 0;
		rdp->clip_answer = rdp->clip_kind;
		if (rdp->clip_data)
			data = NULL;
		clip_event(rdp, LOTSE_CLIP_DATA);
	}
	LeaveCriticalSection(&rdp->clip_lock);
	free(data); /* not asked for, or too much */
	return CHANNEL_RC_OK;
}

static UINT clip_server_capabilities(CliprdrClientContext* clip,
                                     const CLIPRDR_CAPABILITIES* capabilities)
{
	lotse_rdp* rdp = clip->custom;
	/* What the server can do with files: none unless it says so. */
	UINT32 flags = 0;
	const BYTE* at = (const BYTE*)capabilities->capabilitySets;
	for (UINT32 i = 0; at && i < capabilities->cCapabilitiesSets; i++)
	{
		const CLIPRDR_CAPABILITY_SET* set = (const CLIPRDR_CAPABILITY_SET*)at;
		if (set->capabilitySetType == CB_CAPSTYPE_GENERAL)
			flags = ((const CLIPRDR_GENERAL_CAPABILITY_SET*)set)->generalFlags;
		if (set->capabilitySetLength == 0)
			break;
		at += set->capabilitySetLength;
	}
	EnterCriticalSection(&rdp->clip_lock);
	rdp->remote_flags = flags;
	LeaveCriticalSection(&rdp->clip_lock);
	return CHANNEL_RC_OK;
}

/* Called with clip_lock held, on the channel that asked. */
static UINT send_contents(CliprdrClientContext* clip, lotse_rdp* rdp, UINT32 stream,
                          const BYTE* data, UINT32 size)
{
	rdp->file_answered = true;
	CLIPRDR_FILE_CONTENTS_RESPONSE response;
	memset(&response, 0, sizeof(response));
	response.common.msgType = CB_FILECONTENTS_RESPONSE;
	response.common.msgFlags = data ? CB_RESPONSE_OK : CB_RESPONSE_FAIL;
	response.streamId = stream;
	response.cbRequested = data ? size : 0;
	response.requestedData = data;
	return clip->ClientFileContentsResponse(clip, &response);
}

/* The delegate answers within clip_server_contents, where `rdp->clip` is the
 * channel that asked. */
static UINT delegate_answer(wClipboardDelegate* delegate, UINT32 stream, const BYTE* data,
                            UINT32 size)
{
	lotse_rdp* rdp = delegate->custom;
	return send_contents(rdp->clip, rdp, stream, data, size);
}

static UINT file_size_ok(wClipboardDelegate* delegate, const wClipboardFileSizeRequest* request,
                         UINT64 size)
{
	BYTE data[8];
	for (int i = 0; i < 8; i++)
		data[i] = (BYTE)(size >> (8 * i));
	return delegate_answer(delegate, request->streamId, data, sizeof(data));
}

static UINT file_size_failed(wClipboardDelegate* delegate,
                             const wClipboardFileSizeRequest* request, UINT error)
{
	(void)error;
	return delegate_answer(delegate, request->streamId, NULL, 0);
}

static UINT file_range_ok(wClipboardDelegate* delegate, const wClipboardFileRangeRequest* request,
                          const BYTE* data, UINT32 size)
{
	/* An empty range is an answer too. */
	static const BYTE none[1] = { 0 };
	return delegate_answer(delegate, request->streamId, data ? data : none, data ? size : 0);
}

static UINT file_range_failed(wClipboardDelegate* delegate,
                              const wClipboardFileRangeRequest* request, UINT error)
{
	(void)error;
	return delegate_answer(delegate, request->streamId, NULL, 0);
}

/* The most of a file that the server gets in one answer. Windows asks for
 * much less; WinPR would allocate whatever is asked for. */
#define FILE_RANGE_MAX (8u * 1024u * 1024u)

/* The server reads a file of the list it was given: only one of those, and
 * only until the local clipboard changes. */
static UINT clip_server_contents(CliprdrClientContext* clip,
                                 const CLIPRDR_FILE_CONTENTS_REQUEST* request)
{
	lotse_rdp* rdp = clip->custom;
	const UINT32 flags = request->dwFlags & (FILECONTENTS_SIZE | FILECONTENTS_RANGE);
	EnterCriticalSection(&rdp->clip_lock);
	rdp->file_answered = false;
	const bool range_ok = flags == FILECONTENTS_RANGE && request->cbRequested <= FILE_RANGE_MAX;
	if (rdp->clip == clip && rdp->files_listed && files_possible(rdp) &&
	    (flags == FILECONTENTS_SIZE || range_ok))
	{
		wClipboardDelegate* delegate = ClipboardGetDelegate(rdp->clip_system);
		ClipboardLock(rdp->clip_system);
		if (flags == FILECONTENTS_SIZE)
		{
			wClipboardFileSizeRequest size = { request->streamId, request->listIndex };
			(void)delegate->ClientRequestFileSize(delegate, &size);
		}
		else
		{
			wClipboardFileRangeRequest range = { request->streamId, request->listIndex,
				                                 request->nPositionLow, request->nPositionHigh,
				                                 request->cbRequested };
			(void)delegate->ClientRequestFileRange(delegate, &range);
		}
		ClipboardUnlock(rdp->clip_system);
	}
	if (!rdp->file_answered)
		(void)send_contents(clip, rdp, request->streamId, NULL, 0);
	LeaveCriticalSection(&rdp->clip_lock);
	return CHANNEL_RC_OK;
}

/* The channel comes (or goes, with NULL). */
static void set_clip(lotse_rdp* rdp, CliprdrClientContext* clip)
{
	/* Not loaded then; should it be there anyhow, it stays unused. */
	if (rdp->clip_mode != LOTSE_CLIP_MODE_FROM_SERVER && rdp->clip_mode != LOTSE_CLIP_MODE_BOTH)
		clip = NULL;
	EnterCriticalSection(&rdp->clip_lock);
	rdp->clip = clip;
	/* The files of an earlier channel are not read on the next one. */
	rdp->files_listed = false;
	rdp->remote_flags = 0;
	rdp->clip_ready = false;
	rdp->clip_wanted = 0;
	rdp->clip_skip = 0;
	if (rdp->clip_asked)
	{
		rdp->clip_answer = rdp->clip_kind;
		/* There will be no answer any more. */
		rdp->clip_asked = 0;
		free(rdp->clip_data);
		rdp->clip_data = NULL;
		rdp->clip_size = 0;
		clip_event(rdp, LOTSE_CLIP_DATA);
	}
	if (clip)
	{
		clip->custom = rdp;
		clip->MonitorReady = clip_monitor_ready;
		clip->ServerFileContentsRequest = clip_server_contents;
		clip->ServerCapabilities = clip_server_capabilities;
		clip->ServerFormatList = clip_server_formats;
		clip->ServerFormatDataRequest = clip_server_request;
		clip->ServerFormatDataResponse = clip_server_data;
	}
	LeaveCriticalSection(&rdp->clip_lock);
}

static void on_channel_connected(void* context, const ChannelConnectedEventArgs* e)
{
	if (strcmp(e->name, DISP_DVC_CHANNEL_NAME) == 0)
	{
		lotse_rdp* rdp = rdp_of(context);
		DispClientContext* disp = e->pInterface;
		EnterCriticalSection(&rdp->disp_lock);
		disp->custom = rdp;
		disp->DisplayControlCaps = disp_caps;
		rdp->disp = disp;
		rdp->disp_ready = false;
		LeaveCriticalSection(&rdp->disp_lock);
		return;
	}
	if (strcmp(e->name, CLIPRDR_SVC_CHANNEL_NAME) == 0)
	{
		set_clip(rdp_of(context), e->pInterface);
		return;
	}
	freerdp_client_OnChannelConnectedEventHandler(context, e);
}

static void on_channel_disconnected(void* context, const ChannelDisconnectedEventArgs* e)
{
	if (strcmp(e->name, DISP_DVC_CHANNEL_NAME) == 0)
	{
		lotse_rdp* rdp = rdp_of(context);
		EnterCriticalSection(&rdp->disp_lock);
		rdp->disp = NULL;
		rdp->disp_ready = false;
		LeaveCriticalSection(&rdp->disp_lock);
		return;
	}
	if (strcmp(e->name, CLIPRDR_SVC_CHANNEL_NAME) == 0)
	{
		set_clip(rdp_of(context), NULL);
		return;
	}
	freerdp_client_OnChannelDisconnectedEventHandler(context, e);
}

static BOOL pre_connect(freerdp* instance)
{
	rdpContext* context = instance->context;
	PubSub_SubscribeChannelConnected(context->pubSub, on_channel_connected);
	PubSub_SubscribeChannelDisconnected(context->pubSub, on_channel_disconnected);
	return TRUE;
}

static BOOL post_connect(freerdp* instance)
{
	rdpContext* context = instance->context;
	lotse_rdp* rdp = rdp_of(context);
	if (!gdi_init(instance, PIXEL_FORMAT_BGRX32))
		return FALSE;
	rdp_update_lock(context->update);
	const bool ok = replace_image(rdp, context->gdi);
	rdp_update_unlock(context->update);
	if (!ok)
		return FALSE;
	context->update->BeginPaint = begin_paint;
	context->update->EndPaint = end_paint;
	context->update->DesktopResize = desktop_resize;
	return TRUE;
}

static void post_disconnect(freerdp* instance)
{
	PubSub_UnsubscribeChannelConnected(instance->context->pubSub, on_channel_connected);
	PubSub_UnsubscribeChannelDisconnected(instance->context->pubSub, on_channel_disconnected);
	gdi_free(instance);
}

static BOOL client_new(freerdp* instance, rdpContext* context)
{
	(void)context;
	instance->PreConnect = pre_connect;
	instance->PostConnect = post_connect;
	instance->PostDisconnect = post_disconnect;
	instance->Redirect = redirect;
	instance->AuthenticateEx = authenticate;
	instance->VerifyX509Certificate = verify_x509;
	return TRUE;
}

/* Whether FreeRDP can decode H.264 with the graphics hardware here: it must
 * have been built for that, and the device it opens must be there. */
static bool hardware_decoding(void)
{
#ifdef WITH_VAAPI
	return access("/dev/dri/renderD128", R_OK | W_OK) == 0;
#else
	return false;
#endif
}

static bool configure(rdpSettings* s, const lotse_params* p, bool h264)
{
	/* Through an SSH gateway the certificate, TLS and Kerberos are about the
	 * host behind it, not about the local end of the forwarding. */
	if (p->name && !freerdp_settings_set_string(s, FreeRDP_UserSpecifiedServerName, p->name))
		return false;
	return freerdp_settings_set_string(s, FreeRDP_ServerHostname, p->host) &&
	       freerdp_settings_set_uint32(s, FreeRDP_ServerPort, p->port) &&
	       freerdp_settings_set_string(s, FreeRDP_Username, p->user) &&
	       freerdp_settings_set_string(s, FreeRDP_Domain, p->domain) &&
	       freerdp_settings_set_uint32(s, FreeRDP_DesktopWidth, p->width) &&
	       freerdp_settings_set_uint32(s, FreeRDP_DesktopHeight, p->height) &&
	       freerdp_settings_set_uint32(s, FreeRDP_DesktopScaleFactor, p->scale) &&
	       freerdp_settings_set_uint32(s, FreeRDP_DeviceScaleFactor, 100) &&
	       freerdp_settings_set_bool(s, FreeRDP_SupportDisplayControl, TRUE) &&
	       freerdp_settings_set_bool(s, FreeRDP_DynamicResolutionUpdate, TRUE) &&
	       freerdp_settings_set_uint32(s, FreeRDP_ColorDepth, 32) &&
	       freerdp_settings_set_uint32(s, FreeRDP_KeyboardLayout, p->layout) &&
	       force_nla(s) &&
	       freerdp_settings_set_string(s, FreeRDP_CertificateAcceptedFingerprints, NULL) &&
	       /* Every certificate is checked by the main process. */
	       freerdp_settings_set_bool(s, FreeRDP_ExternalCertificateManagement, TRUE) &&
	       freerdp_settings_set_bool(s, FreeRDP_IgnoreCertificate, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_AutoAcceptCertificate, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_AutoReconnectionEnabled, FALSE) &&
	       /* The image is always painted in memory. Hardware only decodes H.264,
	        * so that is asked for only where it can be used. */
	       freerdp_settings_set_bool(s, FreeRDP_SoftwareGdi, TRUE) &&
	       freerdp_settings_set_bool(s, FreeRDP_SupportGraphicsPipeline, TRUE) &&
	       freerdp_settings_set_bool(s, FreeRDP_GfxH264, h264) &&
	       freerdp_settings_set_bool(s, FreeRDP_GfxAVC444, h264) &&
	       freerdp_settings_set_bool(s, FreeRDP_GfxAVC444v2, h264) &&
	       freerdp_settings_set_bool(s, FreeRDP_RemoteFxCodec, TRUE) &&
	       /* The clipboard; files of this machine only where the server may read
	        * ours (GitHub issue 50), and only as pasted from the clipboard. */
	       freerdp_settings_set_bool(s, FreeRDP_RedirectClipboard,
	                                 p->clipboard == LOTSE_CLIP_MODE_FROM_SERVER ||
	                                     p->clipboard == LOTSE_CLIP_MODE_BOTH) &&
	       freerdp_settings_set_uint32(
	           s, FreeRDP_ClipboardFeatureMask,
	           (p->clipboard == LOTSE_CLIP_MODE_BOTH
	                ? CLIPRDR_FLAG_LOCAL_TO_REMOTE | CLIPRDR_FLAG_LOCAL_TO_REMOTE_FILES
	                : 0) |
	               CLIPRDR_FLAG_REMOTE_TO_LOCAL) &&
	       freerdp_settings_set_bool(s, FreeRDP_DeviceRedirection, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_RedirectDrives, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_RedirectSmartCards, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_RedirectPrinters, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_AudioPlayback, FALSE) &&
	       freerdp_settings_set_bool(s, FreeRDP_AudioCapture, FALSE);
}

#ifdef _WIN32
/* Windows sockets must be started once in a process; FreeRDP leaves that to
 * its clients, and without it every name fails to resolve. */
static BOOL global_init(void)
{
	WSADATA data;
	return WSAStartup(MAKEWORD(2, 2), &data) == 0;
}
#endif

lotse_rdp* lotse_rdp_new(const lotse_params* params, const lotse_callbacks* callbacks)
{
	/* Errors only, and never to a file. */
	wLog* root = WLog_GetRoot();
	WLog_SetLogAppenderType(root, WLOG_APPENDER_CONSOLE);
	WLog_SetLogLevel(root, WLOG_ERROR);

	RDP_CLIENT_ENTRY_POINTS entry;
	memset(&entry, 0, sizeof(entry));
	entry.Size = sizeof(entry);
	entry.Version = RDP_CLIENT_INTERFACE_VERSION;
	entry.ContextSize = sizeof(shim_context);
	entry.ClientNew = client_new;
#ifdef _WIN32
	entry.GlobalInit = global_init;
#endif

	lotse_rdp* rdp = calloc(1, sizeof(*rdp));
	if (!rdp)
		return NULL;
	rdpContext* context = freerdp_client_context_new(&entry);
	if (!context)
	{
		free(rdp);
		return NULL;
	}
	rdp->context = (shim_context*)context;
	InitializeCriticalSection(&rdp->lock);
	InitializeCriticalSection(&rdp->disp_lock);
	InitializeCriticalSection(&rdp->clip_lock);
	/* Manual reset: WinPR has no other kind. */
	rdp->changed = CreateEvent(NULL, TRUE, FALSE, NULL);
	rdp->context->rdp = rdp;
	rdp->callbacks = *callbacks;
	rdp->clip_mode = params->clipboard;
	rdp->tunneled = params->name != NULL;
	rdp->clip_system = ClipboardCreate();
	if (rdp->clip_system)
	{
		wClipboardDelegate* delegate = ClipboardGetDelegate(rdp->clip_system);
		delegate->custom = rdp;
		delegate->ClipboardFileSizeSuccess = file_size_ok;
		delegate->ClipboardFileSizeFailure = file_size_failed;
		delegate->ClipboardFileRangeSuccess = file_range_ok;
		delegate->ClipboardFileRangeFailure = file_range_failed;
		rdp->uri_format = ClipboardGetFormatId(rdp->clip_system, "text/uri-list");
		rdp->file_format = ClipboardGetFormatId(rdp->clip_system, file_format_name);
		if (rdp->uri_format == 0)
			rdp->file_format = 0;
	}
	/* Without hardware, everything stays as it is without that setting. */
	rdp->hardware = (params->decode == LOTSE_DECODE_AUTO || params->decode == LOTSE_DECODE_GPU) &&
	                hardware_decoding();
	if (!rdp->changed || !rdp->clip_system ||
	    !configure(context->settings, params, rdp->hardware))
	{
		lotse_rdp_free(rdp);
		return NULL;
	}
	return rdp;
}

static void remember_error(lotse_rdp* rdp)
{
	if (rdp->refused || rdp->redirect_refused)
		return; /* by the user, who knows why, or with a reason of our own */
	rdpContext* context = &rdp->context->common.context;
	/* The user logged off or disconnected on the server: a regular end, not an
	 * error, whatever the closed connection added to it (GitHub issue 29). */
	switch (freerdp_error_info(context->instance))
	{
		case ERRINFO_LOGOFF_BY_USER:
		case ERRINFO_RPC_INITIATED_DISCONNECT_BY_USER:
			return;
		default:
			break;
	}
	const UINT32 code = freerdp_get_last_error(context);
	switch (code)
	{
		case FREERDP_ERROR_SUCCESS:
			break;
		case FREERDP_ERROR_CONNECT_LOGON_FAILURE:
		case FREERDP_ERROR_AUTHENTICATION_FAILED:
		case FREERDP_ERROR_CONNECT_WRONG_PASSWORD:
			rdp->auth_failed = true;
			/* fall through */
		default:
			snprintf(rdp->error, sizeof(rdp->error), "%s", freerdp_get_last_error_string(code));
	}
}

bool lotse_rdp_connect(lotse_rdp* rdp)
{
	freerdp* instance = rdp->context->common.context.instance;
	rdp->attempted = true;
	rdp->connected = freerdp_connect(instance);
	forget_password(instance);
	if (!rdp->connected)
	{
		remember_error(rdp);
		if (!rdp->error[0] && !rdp->refused)
			snprintf(rdp->error, sizeof(rdp->error), "unknown error");
	}
	return rdp->connected;
}

static uint32_t poll_failed(lotse_rdp* rdp)
{
	snprintf(rdp->error, sizeof(rdp->error), "waiting for the server failed");
	return LOTSE_POLL_ENDED;
}

/* An event for the channel that the caller gives back with done_with_event. */
static HANDLE channel_event(lotse_rdp* rdp, lotse_wait channel)
{
#ifndef __APPLE__
	(void)rdp;
#endif
#ifdef _WIN32
	/* There the channel is an event handle already; the copy is closed by the
	 * caller as the event of a descriptor is elsewhere. */
	HANDLE copy = NULL;
	if (!DuplicateHandle(GetCurrentProcess(), (HANDLE)channel, GetCurrentProcess(), &copy, 0,
	                     FALSE, DUPLICATE_SAME_ACCESS))
		return NULL;
	return copy;
#elif defined(__APPLE__)
	/* Without eventfd, winpr closes the descriptor together with the event, so
	 * it gets one of its own, once for the whole connection. */
	if (!rdp->channel)
	{
		const int copy = fcntl((int)channel, F_DUPFD_CLOEXEC, 3);
		if (copy < 0)
			return NULL;
		rdp->channel = CreateFileDescriptorEvent(NULL, FALSE, FALSE, copy, WINPR_FD_READ);
		if (!rdp->channel)
			(void)close(copy);
	}
	return rdp->channel;
#else
	return CreateFileDescriptorEvent(NULL, FALSE, FALSE, (int)channel, WINPR_FD_READ);
#endif
}

static void done_with_event(HANDLE event)
{
#ifdef __APPLE__
	(void)event;
#else
	(void)CloseHandle(event);
#endif
}

uint32_t lotse_rdp_poll(lotse_rdp* rdp, lotse_wait channel, uint32_t timeout_ms)
{
	rdpContext* context = &rdp->context->common.context;
	HANDLE handles[MAX_HANDLES];
	const DWORD count = freerdp_get_event_handles(context, handles, MAX_HANDLES - 2);
	if (count == 0)
		return poll_failed(rdp);
	HANDLE extra = channel_event(rdp, channel);
	if (!extra)
		return poll_failed(rdp);
	handles[count] = extra;
	handles[count + 1] = rdp->changed;
	const DWORD status = WaitForMultipleObjects(count + 2, handles, FALSE, timeout_ms);
	uint32_t result = 0;
	if (status == WAIT_FAILED)
	{
		done_with_event(extra);
		return poll_failed(rdp);
	}
	if (WaitForSingleObject(extra, 0) == WAIT_OBJECT_0)
		result |= LOTSE_POLL_CHANNEL;
	done_with_event(extra);
	send_layout(rdp);
	const BOOL alive = freerdp_check_event_handles(context);
	/* A redirect within the session may have asked for it again. */
	if (freerdp_settings_get_string(context->settings, FreeRDP_Password))
		forget_password(context->instance);
	if (!alive || freerdp_shall_disconnect_context(context))
	{
		remember_error(rdp);
		result |= LOTSE_POLL_ENDED;
	}
	return result;
}

void lotse_rdp_lock(lotse_rdp* rdp, lotse_frame* frame)
{
	EnterCriticalSection(&rdp->lock);
	(void)ResetEvent(rdp->changed);
	frame->pixels = rdp->image;
	frame->width = rdp->width;
	frame->height = rdp->height;
	frame->stride = rdp->width * 4;
	frame->count = rdp->count;
	memcpy(frame->damage, rdp->damage, rdp->count * sizeof(rdp->damage[0]));
	rdp->count = 0;
}

void lotse_rdp_unlock(lotse_rdp* rdp)
{
	LeaveCriticalSection(&rdp->lock);
}

const char* lotse_rdp_error(lotse_rdp* rdp)
{
	return rdp->error;
}

bool lotse_rdp_auth_failed(lotse_rdp* rdp)
{
	return rdp->auth_failed;
}

void lotse_rdp_free(lotse_rdp* rdp)
{
	if (!rdp)
		return;
	rdpContext* context = &rdp->context->common.context;
	if (rdp->attempted)
		(void)freerdp_disconnect(context->instance);
	freerdp_client_context_free(context);
	if (rdp->changed)
		(void)CloseHandle(rdp->changed);
#ifdef __APPLE__
	if (rdp->channel)
		(void)CloseHandle(rdp->channel);
#endif
	DeleteCriticalSection(&rdp->lock);
	DeleteCriticalSection(&rdp->disp_lock);
	DeleteCriticalSection(&rdp->clip_lock);
	free(rdp->clip_data);
	if (rdp->clip_system)
		ClipboardDestroy(rdp->clip_system);
	free(rdp->image);
	free(rdp);
}

void lotse_rdp_key(lotse_rdp* rdp, uint32_t keycode, bool pressed)
{
	const DWORD vk = GetVirtualKeyCodeFromKeycode(keycode, WINPR_KEYCODE_TYPE_XKB);
	const DWORD scancode = GetVirtualScanCodeFromVirtualKeyCode(vk, WINPR_KBD_TYPE_IBM_ENHANCED);
	rdpInput* input = rdp->context->common.context.input;
	if ((vk & 0xFF) == VK_PAUSE)
	{
		/* Has no release, and a sequence of its own. */
		if (pressed)
			(void)freerdp_input_send_keyboard_pause_event(input);
		return;
	}
	/* 0xFF marks keys without a scancode. */
	if (scancode == 0 || RDP_SCANCODE_CODE(scancode) == 0xFF)
		return;
	(void)freerdp_input_send_keyboard_event_ex(input, pressed, FALSE, scancode);
}

void lotse_rdp_type(lotse_rdp* rdp, const uint16_t* units, size_t count)
{
	/* The scancodes of a to z on a US keyboard. */
	static const uint8_t letters[26] = { 0x1e, 0x30, 0x2e, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17,
		                                 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19, 0x10, 0x13,
		                                 0x1f, 0x14, 0x16, 0x2f, 0x11, 0x2d, 0x15, 0x2c };
	rdpContext* context = &rdp->context->common.context;
	rdpInput* input = context->input;
	const bool unicode = freerdp_settings_get_bool(context->settings, FreeRDP_UnicodeInput);
	for (size_t i = 0; i < count; i++)
	{
		const uint16_t unit = units[i];
		if (unicode)
		{
			(void)freerdp_input_send_unicode_keyboard_event(input, 0, unit);
			(void)freerdp_input_send_unicode_keyboard_event(input, KBD_FLAGS_RELEASE, unit);
		}
		else if (unit >= 'a' && unit <= 'z')
		{
			const uint8_t code = letters[unit - 'a'];
			(void)freerdp_input_send_keyboard_event(input, KBD_FLAGS_DOWN, code);
			(void)freerdp_input_send_keyboard_event(input, KBD_FLAGS_RELEASE, code);
		}
	}
}

void lotse_rdp_move(lotse_rdp* rdp, uint16_t x, uint16_t y)
{
	(void)freerdp_input_send_mouse_event(rdp->context->common.context.input, PTR_FLAGS_MOVE, x, y);
}

void lotse_rdp_button(lotse_rdp* rdp, uint8_t button, bool pressed, uint16_t x, uint16_t y)
{
	rdpInput* input = rdp->context->common.context.input;
	UINT16 flags = pressed ? PTR_FLAGS_DOWN : 0;
	switch (button)
	{
		case 1:
			(void)freerdp_input_send_mouse_event(input, flags | PTR_FLAGS_BUTTON1, x, y);
			break;
		case 2:
			(void)freerdp_input_send_mouse_event(input, flags | PTR_FLAGS_BUTTON2, x, y);
			break;
		case 3:
			(void)freerdp_input_send_mouse_event(input, flags | PTR_FLAGS_BUTTON3, x, y);
			break;
		case 4:
		case 5:
			flags = (pressed ? PTR_XFLAGS_DOWN : 0) |
			        (button == 4 ? PTR_XFLAGS_BUTTON1 : PTR_XFLAGS_BUTTON2);
			(void)freerdp_input_send_extended_mouse_event(input, flags, x, y);
			break;
		default:
			break;
	}
}

void lotse_rdp_wheel(lotse_rdp* rdp, int dx, int dy, uint16_t x, uint16_t y)
{
	rdpInput* input = rdp->context->common.context.input;
	const int amounts[2] = { dy, dx };
	for (int i = 0; i < 2; i++)
	{
		const UINT16 kind = i == 0 ? PTR_FLAGS_WHEEL : PTR_FLAGS_HWHEEL;
		/* At most 255 in one event, as a 9 bit two's complement number. */
		int rest = amounts[i] > 4096 ? 4096 : (amounts[i] < -4096 ? -4096 : amounts[i]);
		while (rest != 0)
		{
			const int step = rest > 255 ? 255 : (rest < -255 ? -255 : rest);
			const UINT16 value = (UINT16)(step & WheelRotationMask);
			(void)freerdp_input_send_mouse_event(input, (UINT16)(kind | value), x, y);
			rest -= step;
		}
	}
}

void lotse_rdp_locks(lotse_rdp* rdp, bool scroll, bool num, bool caps)
{
	const UINT32 flags = (scroll ? KBD_SYNC_SCROLL_LOCK : 0) | (num ? KBD_SYNC_NUM_LOCK : 0) |
	                     (caps ? KBD_SYNC_CAPS_LOCK : 0);
	(void)freerdp_input_send_synchronize_event(rdp->context->common.context.input, flags);
}

void lotse_rdp_resize(lotse_rdp* rdp, uint32_t width, uint32_t height, uint32_t scale)
{
	/* The protocol wants an even width, 200 to 8192 pixels and 100 to 500 %. */
	width &= ~1u;
	if (width < 200 || height < 200 || width > 8192 || height > 8192)
		return;
	scale = scale < 100 ? 100 : (scale > 500 ? 500 : scale);
	EnterCriticalSection(&rdp->disp_lock);
	rdp->resize_due = rdp->resize_due || rdp->want_width != width ||
	                  rdp->want_height != height || rdp->want_scale != scale;
	rdp->want_width = width;
	rdp->want_height = height;
	rdp->want_scale = scale;
	LeaveCriticalSection(&rdp->disp_lock);
	send_layout(rdp);
}

bool lotse_rdp_dynamic(lotse_rdp* rdp)
{
	EnterCriticalSection(&rdp->disp_lock);
	const bool ready = rdp->disp && rdp->disp_ready;
	LeaveCriticalSection(&rdp->disp_lock);
	return ready;
}

uint32_t lotse_rdp_clip_events(lotse_rdp* rdp)
{
	EnterCriticalSection(&rdp->clip_lock);
	const uint32_t events = rdp->clip_events;
	rdp->clip_events = 0;
	LeaveCriticalSection(&rdp->clip_lock);
	return events;
}

bool lotse_rdp_hardware(lotse_rdp* rdp)
{
	return rdp->hardware;
}

void lotse_rdp_clip_offer(lotse_rdp* rdp, uint32_t kinds)
{
	EnterCriticalSection(&rdp->clip_lock);
	/* Something else is copied: the files of before are not read any more. */
	rdp->files_listed = false;
	if (rdp->clip && rdp->clip_ready && rdp->clip_mode == LOTSE_CLIP_MODE_BOTH)
		(void)send_offer(rdp, rdp->clip, kinds);
	LeaveCriticalSection(&rdp->clip_lock);
}

bool lotse_rdp_clip_request(lotse_rdp* rdp, uint32_t kind)
{
	bool ok = false;
	EnterCriticalSection(&rdp->clip_lock);
	if (rdp->clip && rdp->clip_ready && (kind == LOTSE_KIND_TEXT || kind == LOTSE_KIND_IMAGE))
	{
		CLIPRDR_FORMAT_DATA_REQUEST request;
		memset(&request, 0, sizeof(request));
		request.common.msgType = CB_FORMAT_DATA_REQUEST;
		request.requestedFormatId = kind == LOTSE_KIND_IMAGE ? CF_DIB : CF_UNICODETEXT;
		/* A server that never answered is not waited for any longer than a
		 * paste is; otherwise every later answer would count for the one
		 * before. */
		const uint64_t now = GetTickCount64();
		if (now - rdp->clip_last > 10000)
		{
			rdp->clip_asked = 0;
			rdp->clip_skip = 0;
		}
		rdp->clip_last = now;
		rdp->clip_asked++;
		rdp->clip_kind = kind;
		ok = rdp->clip->ClientFormatDataRequest(rdp->clip, &request) == CHANNEL_RC_OK;
		if (!ok)
			rdp->clip_asked--;
	}
	LeaveCriticalSection(&rdp->clip_lock);
	return ok;
}

void lotse_rdp_clip_answer(lotse_rdp* rdp, const uint8_t* data, uint32_t size)
{
	EnterCriticalSection(&rdp->clip_lock);
	if (rdp->clip && rdp->clip_ready && rdp->clip_wanted)
	{
		/* Text or a picture is no list of files. */
		if (rdp->clip_mode != LOTSE_CLIP_MODE_BOTH || rdp->clip_wanted_files)
			data = NULL;
		rdp->clip_wanted = 0;
		(void)send_data(rdp->clip, data, size);
	}
	LeaveCriticalSection(&rdp->clip_lock);
}

/* The list of files that the server pastes, as the protocol has it, made
 * from a text/uri-list; FreeRDP keeps the files for the requests of their
 * contents. Called with clip_lock held. */
static bool file_list(lotse_rdp* rdp, const uint8_t* uris, uint32_t size, BYTE** list,
                      UINT32* list_size)
{
	ClipboardLock(rdp->clip_system);
	UINT32 length = 0;
	void* descriptors = NULL;
	if (ClipboardSetData(rdp->clip_system, rdp->uri_format, uris, size))
	{
		length = 0;
		descriptors = ClipboardGetData(rdp->clip_system, rdp->file_format, &length);
	}
	ClipboardUnlock(rdp->clip_system);
	if (!descriptors)
		return false;
	const UINT32 flags = file_flags(rdp);
	const UINT error =
	    cliprdr_serialize_file_list_ex(flags, (const FILEDESCRIPTORW*)descriptors,
	                                   length / sizeof(FILEDESCRIPTORW), list, list_size);
	free(descriptors);
	return error == 0 && *list != NULL;
}

void lotse_rdp_clip_answer_files(lotse_rdp* rdp, const uint8_t* uris, uint32_t size)
{
	EnterCriticalSection(&rdp->clip_lock);
	/* The files of before are not read any more. */
	rdp->files_listed = false;
	/* Only a request for files: the call that only ends the reading leaves
	 * a request for text or a picture to its own answer. */
	if (rdp->clip && rdp->clip_ready && rdp->clip_wanted && rdp->clip_wanted_files)
	{
		rdp->clip_wanted = 0;
		BYTE* list = NULL;
		UINT32 list_size = 0;
		if (!uris || size == 0 || !files_possible(rdp) ||
		    !file_list(rdp, uris, size, &list, &list_size))
		{
			free(list);
			list = NULL;
			list_size = 0;
		}
		rdp->files_listed = list != NULL;
		(void)send_data(rdp->clip, list, list_size);
		free(list);
	}
	LeaveCriticalSection(&rdp->clip_lock);
}

uint8_t* lotse_rdp_clip_take(lotse_rdp* rdp, uint32_t* size, uint32_t* kind)
{
	EnterCriticalSection(&rdp->clip_lock);
	uint8_t* data = rdp->clip_data;
	*size = rdp->clip_size;
	*kind = rdp->clip_answer;
	rdp->clip_data = NULL;
	rdp->clip_size = 0;
	LeaveCriticalSection(&rdp->clip_lock);
	return data;
}

void lotse_rdp_clip_free(uint8_t* data)
{
	free(data);
}
