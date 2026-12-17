/* SPDX-License-Identifier: GPL-3.0-or-later */
/* Test server for what freerdp-shadow-cli3 does not offer: display control, the
 * clipboard, input reports and redirection. F9, F10, F7 and F8 make it copy a
 * text, a long text, something that is neither text nor a picture, and paste
 * text. F6 and F4 make it copy a picture and a picture with a header that lies,
 * F5 makes it paste a picture, F1 paste files: their list, the size of each
 * file and its first 64 bytes, then 9 MiB at once and one past the list;
 * F12 reads those files again. F3 ends the session as a user's logoff
 * does, F2 as an idle timeout does. Windows+R, then "logoff" typed as
 * Unicode and Enter end it as a logoff too, as the Run box of Windows does; after F11
 * they do nothing, as where Run is turned off. Listens on 127.0.0.1 only,
 * requires NLA.
 *
 * Usage: rdp-test-server PORT CERT KEY SAM [redirect]
 *
 * What the client does is reported line by line on stdout. "redirect" sends the
 * first client back to this server before it gets an image. */
#include <stdio.h>
#include <string.h>
#include <arpa/inet.h>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>

#include <freerdp/channels/wtsvc.h>
#include <freerdp/channels/channels.h>
#include <freerdp/crypto/certificate.h>
#include <freerdp/crypto/privatekey.h>
#include <freerdp/freerdp.h>
#include <freerdp/input.h>
#include <freerdp/listener.h>
#include <freerdp/peer.h>
#include <freerdp/redirection.h>
#include <freerdp/server/cliprdr.h>
#include <freerdp/server/disp.h>
#include <freerdp/utils/cliprdr_utils.h>
#include <winpr/ssl.h>
#include <winpr/wtsapi.h>

static const char* cert_file;
static const char* key_file;
static const char* sam_file;
static bool redirect_next;

typedef struct
{
	rdpContext context;
	freerdp_peer* peer;
	HANDLE vcm;
	DispServerContext* disp;
	bool disp_open;
	CliprdrServerContext* clip;
	/* The client's id of FileGroupDescriptorW, 0 if it has none, and the
	 * files that it pasted last. */
	UINT32 file_format;
	FILEDESCRIPTORW* files;
	UINT32 file_count;
	bool long_text;
	bool bad_picture;
	UINT32 asked;
	bool active;
	UINT32 new_width, new_height;
	/* Why the server is to end the session, as Windows tells it; 0 for not. */
	UINT32 end_reason;
	/* Windows is held down; Windows+R opened "Run", and what was typed into
	 * it since; F11 turned "Run" off. */
	bool windows_down;
	bool run_open;
	char typed[16];
	size_t typed_len;
	bool no_run;
} client;

#define REPORT(...)          \
	do                       \
	{                        \
		printf(__VA_ARGS__); \
		printf("\n");        \
		fflush(stdout);      \
	} while (0)

static UINT on_layout(DispServerContext* disp, const DISPLAY_CONTROL_MONITOR_LAYOUT_PDU* pdu)
{
	client* c = disp->custom;
	const DISPLAY_CONTROL_MONITOR_LAYOUT* m = &pdu->Monitors[0];
	REPORT("layout %u %u scale %u", m->Width, m->Height, m->DesktopScaleFactor);
	c->new_width = m->Width;
	c->new_height = m->Height;
	return CHANNEL_RC_OK;
}

static UINT clip_offered(CliprdrServerContext* clip, const CLIPRDR_FORMAT_LIST* list)
{
	client* c = clip->custom;
	REPORT("clip offer %u", list->numFormats);
	printf("clip formats");
	c->file_format = 0;
	for (UINT32 i = 0; i < list->numFormats; i++)
	{
		const char* name = list->formats[i].formatName;
		printf(" %u", list->formats[i].formatId);
		if (name)
			printf(" %s", name);
		if (name && strcmp(name, "FileGroupDescriptorW") == 0)
			c->file_format = list->formats[i].formatId;
	}
	REPORT("%s", "");
	CLIPRDR_FORMAT_LIST_RESPONSE response = { 0 };
	response.common.msgType = CB_FORMAT_LIST_RESPONSE;
	response.common.msgFlags = CB_RESPONSE_OK;
	return clip->ServerFormatListResponse(clip, &response);
}

static UINT clip_response(CliprdrServerContext* clip, const CLIPRDR_FORMAT_LIST_RESPONSE* response)
{
	(void)clip;
	REPORT("clip accepted %d", response->common.msgFlags == CB_RESPONSE_OK);
	return CHANNEL_RC_OK;
}

/* Asks for the size and the first bytes of each file, as Windows does when
 * it pastes them. Stream ids: the index for contents, 100 more for sizes. */
static void read_files(client* c, const FILEDESCRIPTORW* files, UINT32 count)
{
	for (UINT32 i = 0; i < count; i++)
	{
		if (files[i].dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)
			continue;
		CLIPRDR_FILE_CONTENTS_REQUEST request = { 0 };
		request.common.msgType = CB_FILECONTENTS_REQUEST;
		request.listIndex = i;
		request.streamId = 100 + i;
		request.dwFlags = FILECONTENTS_SIZE;
		request.cbRequested = 8;
		c->clip->ServerFileContentsRequest(c->clip, &request);
		request.streamId = i;
		request.dwFlags = FILECONTENTS_RANGE;
		request.cbRequested = 64;
		c->clip->ServerFileContentsRequest(c->clip, &request);
	}
	/* Too much at once is refused, */
	CLIPRDR_FILE_CONTENTS_REQUEST large = { 0 };
	large.common.msgType = CB_FILECONTENTS_REQUEST;
	large.streamId = 98;
	large.dwFlags = FILECONTENTS_RANGE;
	large.cbRequested = 9u * 1024u * 1024u;
	if (count > 0)
		c->clip->ServerFileContentsRequest(c->clip, &large);
	/* and one past the list. */
	CLIPRDR_FILE_CONTENTS_REQUEST beyond = { 0 };
	beyond.common.msgType = CB_FILECONTENTS_REQUEST;
	beyond.listIndex = count;
	beyond.streamId = 99;
	beyond.dwFlags = FILECONTENTS_RANGE;
	beyond.cbRequested = 64;
	c->clip->ServerFileContentsRequest(c->clip, &beyond);
}

static void report_files(client* c, const BYTE* data, UINT32 size)
{
	FILEDESCRIPTORW* files = NULL;
	UINT32 count = 0;
	if (cliprdr_parse_file_list(data, size, &files, &count) != CHANNEL_RC_OK)
	{
		REPORT("clip files bad");
		return;
	}
	REPORT("clip files %u", count);
	for (UINT32 i = 0; i < count; i++)
	{
		char* name = ConvertWCharNToUtf8Alloc(files[i].cFileName, ARRAYSIZE(files[i].cFileName),
		                                      NULL);
		const bool folder = files[i].dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY;
		REPORT("clip file %u %s %s", i, folder ? "folder" : "file", name ? name : "?");
		free(name);
	}
	free(c->files);
	c->files = files;
	c->file_count = count;
	read_files(c, files, count);
}

static UINT clip_contents(CliprdrServerContext* clip,
                          const CLIPRDR_FILE_CONTENTS_RESPONSE* response)
{
	(void)clip;
	const UINT32 stream = response->streamId;
	const UINT32 size = response->cbRequested;
	const BYTE* d = response->requestedData;
	if (response->common.msgFlags != CB_RESPONSE_OK)
		REPORT("clip contents %u refused", stream);
	else if (stream >= 100 && size == 8 && d)
	{
		UINT64 length = 0;
		for (int i = 7; i >= 0; i--)
			length = (length << 8) | d[i];
		REPORT("clip size %u %llu", stream - 100, (unsigned long long)length);
	}
	else
		REPORT("clip contents %u %.*s", stream, (int)size, d ? (const char*)d : "");
	return CHANNEL_RC_OK;
}

static UINT clip_data(CliprdrServerContext* clip, const CLIPRDR_FORMAT_DATA_RESPONSE* response)
{
	client* c = clip->custom;
	const UINT32 size = response->common.dataLen;
	const BYTE* d = response->requestedFormatData;
	if (c->asked != 0 && c->asked == c->file_format && response->common.msgFlags == CB_RESPONSE_OK)
	{
		report_files(c, d, size);
		return CHANNEL_RC_OK;
	}
	if (c->asked == CF_DIB && response->common.msgFlags == CB_RESPONSE_OK && size >= 40)
	{
		/* Header size, width, height, bits, and the pixels if they are few. */
		printf("clip picture %u %u %d %d %u", size, d[0], (int)d[4], (int)d[8], d[14]);
		for (UINT32 i = 40; i < size && size <= 72; i++)
			printf(" %02x", d[i]);
		REPORT("%s", "");
		return CHANNEL_RC_OK;
	}
	if (response->common.msgFlags != CB_RESPONSE_OK || size > 100)
	{
		REPORT("clip data %d %u", response->common.msgFlags == CB_RESPONSE_OK, size);
		return CHANNEL_RC_OK;
	}
	printf("clip text");
	for (UINT32 i = 0; i < size; i++)
		printf(" %02x", response->requestedFormatData[i]);
	REPORT("%s", "");
	return CHANNEL_RC_OK;
}

static UINT clip_request(CliprdrServerContext* clip, const CLIPRDR_FORMAT_DATA_REQUEST* request)
{
	client* c = clip->custom;
	REPORT("clip request %u", request->requestedFormatId);
	static const BYTE text[] = "G\0r\0\xfc\0\xdf\0e\0\r\0\n\0x\0\0";
	/* Two by two pixels of three bytes, the bottom row first, rows padded:
	 * blue, green above red, white. */
	static const BYTE picture[] = { 40, 0,   0,   0,   2, 0, 0,   0,   2,   0, 0, 0, 1, 0,
		                            24, 0,   0,   0,   0, 0, 16,  0,   0,   0, 0, 0, 0, 0,
		                            0,  0,   0,   0,   0, 0, 0,   0,   0,   0, 0, 0,
		                            0,  0,   255, 255, 255, 255, 0, 0,
		                            255, 0,  0,   0,   255, 0,   0, 0 };
	const bool wants_picture = request->requestedFormatId == CF_DIB;
	const UINT32 size =
	    wants_picture ? sizeof(picture) : c->long_text ? 400002 : sizeof(text);
	BYTE* data = calloc(1, size);
	if (wants_picture)
	{
		memcpy(data, picture, sizeof(picture));
		/* A width that the data does not hold. */
		if (c->bad_picture)
			data[4] = 200;
	}
	else if (c->long_text)
		for (UINT32 i = 0; i < 400000; i += 2)
			data[i] = 'L';
	else
		memcpy(data, text, sizeof(text));
	CLIPRDR_FORMAT_DATA_RESPONSE response = { 0 };
	response.common.msgType = CB_FORMAT_DATA_RESPONSE;
	response.common.msgFlags = CB_RESPONSE_OK;
	response.common.dataLen = size;
	response.requestedFormatData = data;
	const UINT rc = clip->ServerFormatDataResponse(clip, &response);
	free(data);
	return rc;
}

static void copy_or_paste(client* c, UINT8 code)
{
	if (!c->clip)
		return;
	if (code == 0x42 || code == 0x3f || code == 0x3b)
	{
		/* Files only as the client offered them. */
		const UINT32 format = code == 0x3b   ? c->file_format
		                      : code == 0x3f ? CF_DIB
		                                     : CF_UNICODETEXT;
		if (format == 0)
		{
			REPORT("clip no files");
			return;
		}
		CLIPRDR_FORMAT_DATA_REQUEST request = { 0 };
		request.common.msgType = CB_FORMAT_DATA_REQUEST;
		request.requestedFormatId = format;
		c->asked = format;
		c->clip->lastRequestedFormatId = format;
		c->clip->ServerFormatDataRequest(c->clip, &request);
	}
	else
	{
		c->long_text = code == 0x44;
		c->bad_picture = code == 0x3e;
		const UINT32 id = code == 0x41                   ? CF_METAFILEPICT
		                  : (code == 0x40 || code == 0x3e) ? CF_DIB
		                                                   : CF_UNICODETEXT;
		CLIPRDR_FORMAT format = { id, NULL };
		CLIPRDR_FORMAT_LIST list = { 0 };
		list.common.msgType = CB_FORMAT_LIST;
		list.numFormats = 1;
		list.formats = &format;
		c->clip->ServerFormatList(c->clip, &list);
	}
}

static void open_clipboard(client* c)
{
	c->clip = cliprdr_server_context_new(c->vcm);
	c->clip->custom = c;
	c->clip->rdpcontext = &c->context;
	c->clip->useLongFormatNames = TRUE;
	c->clip->autoInitializationSequence = TRUE;
	c->clip->streamFileClipEnabled = TRUE;
	c->clip->fileClipNoFilePaths = TRUE;
	c->clip->hasHugeFileSupport = TRUE;
	c->clip->ClientFileContentsResponse = clip_contents;
	c->clip->ClientFormatList = clip_offered;
	c->clip->ClientFormatListResponse = clip_response;
	c->clip->ClientFormatDataRequest = clip_request;
	c->clip->ClientFormatDataResponse = clip_data;
	REPORT("clip start %d", c->clip->Start(c->clip) == CHANNEL_RC_OK);
}

/* Windows+R, "logoff" and Enter, as the Run box of Windows takes them. */
static void run_box(client* c, UINT16 flags, UINT8 code)
{
	const bool down = !(flags & KBD_FLAGS_RELEASE);
	if (code == 0x5b && (flags & KBD_FLAGS_EXTENDED))
		c->windows_down = down;
	else if (down && code == 0x13 && c->windows_down && !c->no_run)
	{
		c->run_open = true;
		c->typed_len = 0;
	}
	else if (down && code == 0x57)
		c->no_run = true;
	else if (down && code == 0x1c && c->run_open)
	{
		c->run_open = false;
		c->typed[c->typed_len] = 0;
		REPORT("run %s", c->typed);
		if (strcmp(c->typed, "logoff") == 0)
			c->end_reason = ERRINFO_LOGOFF_BY_USER;
	}
}

static BOOL on_unicode(rdpInput* input, UINT16 flags, UINT16 code)
{
	client* c = (client*)input->context;
	const bool down = !(flags & KBD_FLAGS_RELEASE);
	REPORT("unicode %04x %s", code, down ? "down" : "up");
	if (down && c->run_open && code >= 0x20 && code < 0x7f && c->typed_len + 1 < sizeof(c->typed))
		c->typed[c->typed_len++] = (char)code;
	return TRUE;
}

static BOOL on_key(rdpInput* input, UINT16 flags, UINT8 code)
{
	run_box((client*)input->context, flags, code);
	if (!(flags & KBD_FLAGS_RELEASE) && ((code >= 0x3e && code <= 0x44) || code == 0x3b))
		copy_or_paste((client*)input->context, code);
	if (!(flags & KBD_FLAGS_RELEASE) && code == 0x58 && ((client*)input->context)->clip)
		read_files((client*)input->context, ((client*)input->context)->files,
		           ((client*)input->context)->file_count);
	if (!(flags & KBD_FLAGS_RELEASE) && (code == 0x3d || code == 0x3c))
		((client*)input->context)->end_reason = code == 0x3d ? ERRINFO_LOGOFF_BY_USER : ERRINFO_IDLE_TIMEOUT;
	REPORT("key %02x %s%s%s", code, (flags & KBD_FLAGS_RELEASE) ? "up" : "down",
	       (flags & KBD_FLAGS_EXTENDED) ? " extended" : "",
	       (flags & KBD_FLAGS_EXTENDED1) ? " extended1" : "");
	return TRUE;
}

static BOOL on_mouse(rdpInput* input, UINT16 flags, UINT16 x, UINT16 y)
{
	(void)input;
	REPORT("mouse %04x %u %u", flags, x, y);
	return TRUE;
}

static BOOL on_mouse_ex(rdpInput* input, UINT16 flags, UINT16 x, UINT16 y)
{
	(void)input;
	REPORT("xmouse %04x %u %u", flags, x, y);
	return TRUE;
}

static BOOL on_sync(rdpInput* input, UINT32 flags)
{
	(void)input;
	REPORT("sync %u", flags);
	return TRUE;
}

static BOOL post_connect(freerdp_peer* peer)
{
	REPORT("connected %s", freerdp_settings_get_string(peer->context->settings, FreeRDP_Username));
	REPORT("desktop %u %u layout %x",
	       freerdp_settings_get_uint32(peer->context->settings, FreeRDP_DesktopWidth),
	       freerdp_settings_get_uint32(peer->context->settings, FreeRDP_DesktopHeight),
	       freerdp_settings_get_uint32(peer->context->settings, FreeRDP_KeyboardLayout));
	return TRUE;
}

static BOOL activate(freerdp_peer* peer)
{
	client* c = (client*)peer->context;
	REPORT("activate");
	if (redirect_next)
	{
		redirect_next = false;
		rdpRedirection* r = redirection_new();
		UINT32 incorrect = 0;
		static const char host[] = "1\0002\0007\000.\0000\000.\0000\000.\0001\000\0";
		redirection_set_flags(r, LB_TARGET_NET_ADDRESS);
		redirection_set_session_id(r, 1);
		redirection_set_byte_option(r, LB_TARGET_NET_ADDRESS, (const BYTE*)host, sizeof(host));
		redirection_set_string_option(r, LB_TARGET_NET_ADDRESS, "127.0.0.1");
		if (!redirection_settings_are_valid(r, &incorrect))
			REPORT("redirection invalid %x", incorrect);
		REPORT("redirect %d", peer->SendServerRedirection(peer, r));
		redirection_free(r);
		return TRUE;
	}
	c->active = true;
	return TRUE;
}

static BOOL context_new(freerdp_peer* peer, rdpContext* context)
{
	client* c = (client*)context;
	c->peer = peer;
	c->vcm = WTSOpenServerA((LPSTR)peer->context);
	return c->vcm && c->vcm != INVALID_HANDLE_VALUE;
}

static void context_free(freerdp_peer* peer, rdpContext* context)
{
	(void)peer;
	client* c = (client*)context;
	if (c->clip)
	{
		c->clip->Stop(c->clip);
		cliprdr_server_context_free(c->clip);
	}
	if (c->disp)
	{
		if (c->disp_open)
			c->disp->Close(c->disp);
		disp_server_context_free(c->disp);
	}
	WTSCloseServer(c->vcm);
}

static DWORD WINAPI serve(LPVOID arg)
{
	freerdp_peer* peer = arg;
	peer->ContextSize = sizeof(client);
	peer->ContextNew = context_new;
	peer->ContextFree = context_free;
	if (!freerdp_peer_context_new(peer))
		return 1;
	client* c = (client*)peer->context;
	rdpSettings* s = peer->context->settings;
	rdpPrivateKey* key = freerdp_key_new_from_file(key_file);
	rdpCertificate* cert = freerdp_certificate_new_from_file(cert_file);
	freerdp_settings_set_pointer_len(s, FreeRDP_RdpServerRsaKey, key, 1);
	freerdp_settings_set_pointer_len(s, FreeRDP_RdpServerCertificate, cert, 1);
	freerdp_settings_set_string(s, FreeRDP_NtlmSamFile, sam_file);
	freerdp_settings_set_bool(s, FreeRDP_NlaSecurity, TRUE);
	freerdp_settings_set_bool(s, FreeRDP_TlsSecurity, FALSE);
	freerdp_settings_set_bool(s, FreeRDP_RdpSecurity, FALSE);
	freerdp_settings_set_uint32(s, FreeRDP_ColorDepth, 32);
	freerdp_settings_set_bool(s, FreeRDP_SupportDynamicChannels, TRUE);
	freerdp_settings_set_bool(s, FreeRDP_UnicodeInput, TRUE);
	peer->PostConnect = post_connect;
	peer->Activate = activate;
	peer->context->input->KeyboardEvent = on_key;
	peer->context->input->UnicodeKeyboardEvent = on_unicode;
	peer->context->input->MouseEvent = on_mouse;
	peer->context->input->ExtendedMouseEvent = on_mouse_ex;
	peer->context->input->SynchronizeEvent = on_sync;
	peer->Initialize(peer);
	for (;;)
	{
		HANDLE handles[MAXIMUM_WAIT_OBJECTS];
		DWORD count = peer->GetEventHandles(peer, handles, MAXIMUM_WAIT_OBJECTS - 1);
		if (count == 0)
			break;
		handles[count++] = WTSVirtualChannelManagerGetEventHandle(c->vcm);
		WaitForMultipleObjects(count, handles, FALSE, 50);
		/* Dynamic channels only once the client is ready for them. */
		if (!peer->CheckFileDescriptor(peer) ||
		    !WTSVirtualChannelManagerCheckFileDescriptorEx(c->vcm, c->active))
			break;
		if (c->active && !c->disp_open && WTSVirtualChannelManagerIsChannelJoined(c->vcm, "drdynvc") &&
		    WTSVirtualChannelManagerGetDrdynvcState(c->vcm) == DRDYNVC_STATE_READY)
		{
			c->disp = disp_server_context_new(c->vcm);
			c->disp->custom = c;
			c->disp->rdpcontext = peer->context;
			c->disp->MaxNumMonitors = 1;
			c->disp->MaxMonitorAreaFactorA = 8192;
			c->disp->MaxMonitorAreaFactorB = 8192;
			c->disp->DispMonitorLayout = on_layout;
			c->disp_open = c->disp->Open(c->disp) == CHANNEL_RC_OK;
			REPORT("disp %d %d", c->disp_open, c->disp->DisplayControlCaps(c->disp) == CHANNEL_RC_OK);
		}
		if (c->active && !c->clip && WTSVirtualChannelManagerIsChannelJoined(c->vcm, "cliprdr"))
			open_clipboard(c);
		if (c->end_reason)
		{
			freerdp_set_error_info(peer->context->rdp, c->end_reason);
			REPORT("end %x %d", c->end_reason, freerdp_send_error_info(peer->context->rdp));
			break;
		}
		/* A new size reactivates the client. The same size needs none, and
		   the next one waits until the client has confirmed the last:
		   FreeRDP 3.34 refuses a Confirm Active that comes while the
		   connection is active again. */
		if (c->new_width && c->active)
		{
			const UINT32 width = c->new_width;
			const UINT32 height = c->new_height;
			c->new_width = 0;
			if (width != freerdp_settings_get_uint32(s, FreeRDP_DesktopWidth) ||
			    height != freerdp_settings_get_uint32(s, FreeRDP_DesktopHeight))
			{
				freerdp_settings_set_uint32(s, FreeRDP_DesktopWidth, width);
				freerdp_settings_set_uint32(s, FreeRDP_DesktopHeight, height);
				c->active = false;
				peer->context->update->DesktopResize(peer->context);
			}
		}
	}
	REPORT("disconnected");
	peer->Disconnect(peer);
	freerdp_peer_context_free(peer);
	freerdp_peer_free(peer);
	return 0;
}

static BOOL accepted(freerdp_listener* listener, freerdp_peer* peer)
{
	(void)listener;
	HANDLE thread = CreateThread(NULL, 0, serve, peer, 0, NULL);
	if (thread)
		CloseHandle(thread);
	return thread != NULL;
}

int main(int argc, char** argv)
{
	if (argc < 5)
		return 2;
	const UINT16 port = (UINT16)atoi(argv[1]);
	cert_file = argv[2];
	key_file = argv[3];
	sam_file = argv[4];
	redirect_next = argc > 5 && strcmp(argv[5], "redirect") == 0;
	winpr_InitializeSSL(WINPR_SSL_INIT_DEFAULT);
	WTSRegisterWtsApiFunctionTable(FreeRDP_InitWtsApi());
	freerdp_listener* listener = freerdp_listener_new();
	listener->PeerAccepted = accepted;
	if (!listener->Open(listener, "127.0.0.1", port))
		return 1;
	REPORT("listening");
	for (;;)
	{
		HANDLE handles[32];
		DWORD count = listener->GetEventHandles(listener, handles, 32);
		if (count == 0)
			break;
		WaitForMultipleObjects(count, handles, FALSE, INFINITE);
		if (!listener->CheckFileDescriptor(listener))
			break;
	}
	return 0;
}
