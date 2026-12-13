// request.cpp - A COMPILED BLR REQUEST in the engine linked into this
// process: CMP_compile's statement, EXE_start, EXE_send, EXE_receive -
// the executor as jrd.cpp drives it for isc_compile_request /
// isc_start_and_send / isc_receive - with the message layouts taken from
// the compiled request itself (MessageNode's Format), not restated here.
#include "../fc_cxx_engine.h"
#include "../jrd/req.h"
#include "../jrd/Statement.h"
#include "../jrd/exe_proto.h"
#include "../jrd/mov_proto.h"
#include "../jrd/intl.h"
#include "../common/classes/NoThrowTimeStamp.h"
#include <cstdio>
#include "../dsql/StmtNodes.h"

using namespace Jrd;
using namespace Firebird;

namespace
{
// the message the request is stopped at, with its layout
const Format* stopped_at(Request* request, USHORT& number)
{
	const MessageNode* const message = nodeAs<MessageNode>(request->req_message);
	if (!message)
		throw std::runtime_error("the request is not stopped at a message");
	number = message->messageNumber;
	return message->getFormat(request);
}

// Run the request to its next send. EXE_receive does that before it
// looks at the message it was asked for, and nothing else reachable from
// here does (execute_looper is static in exe.cpp) - so it is asked for a
// message of no length: the looper runs, the length check refuses, and
// the request is left stopped at the send with nothing moved.
bool run_to_send(thread_db* tdbb, Request* request)
{
	if (!(request->req_flags & req_active))
		return false;
	if (request->req_operation != Request::req_send)
	{
		try
		{
			EXE_receive(tdbb, request, 0xFFFF, 0, nullptr);
		}
		catch (const status_exception& e)
		{
			const ISC_STATUS* const v = e.value();
			const bool refused = v[1] == isc_port_len || (v[1] == isc_req_sync && (request->req_flags & req_active) &&
				request->req_operation == Request::req_send);
			if (!refused)
				throw;
			tdbb->tdbb_status_vector->init();
		}
	}
	return (request->req_flags & req_active) && request->req_operation == Request::req_send;
}

std::string text_of(thread_db* tdbb, const dsc& desc)
{
	if (desc.dsc_dtype == dtype_timestamp)
	{
		// the engine's own text of a TIMESTAMP here is the legacy
		// 31-DEC-2023 form (no client dialect on this path); print what
		// a dialect 3 CAST prints
		struct tm t;
		int fractions = 0;
		NoThrowTimeStamp::decode_timestamp(*(const ISC_TIMESTAMP*) desc.dsc_address, &t, &fractions);
		char text[40];
		snprintf(text, sizeof(text), "%04d-%02d-%02d %02d:%02d:%02d.%04d", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday,
			t.tm_hour, t.tm_min, t.tm_sec, fractions);
		return text;
	}
	MoveBuffer buffer;
	UCHAR* p = nullptr;
	const ULONG n = MOV_make_string2(tdbb, &desc, ttype_utf8, &p, buffer);
	return std::string((const char*) p, n);
}
}

// database, request BLR (hex), then one argument per input parameter
// (NULL = a NULL parameter)
//   -> every message the request sends, one a line: `<message number>:`
//      and its (value, null flag) pairs as text joined by `|`, a NULL as
//      <null>; a trailing field without a flag (a cursor's EOF) as itself
FC_CXX_INTERNAL_SNIPPET(live_request, "live.request")
{
	fccxx::Live live(fccxx::need(a, 0));
	const std::string blr = fccxx::unhex(fccxx::need(a, 1));
	FbLocalStatus st;
	JRequest* const jr = live.att->compileRequest(&st, (unsigned) blr.size(), (const UCHAR*) blr.data());
	if (st->getState() & IStatus::STATE_ERRORS)
		status_exception::raise(&st);

	std::string out;
	try
	{
		out = live.with([&](thread_db* tdbb) {
			Request* const request = jr->getHandle()->getUserRequest(tdbb, 0);
			EXE_unwind(tdbb, request);
			EXE_start(tdbb, request, tdbb->getTransaction());

			std::string lines;
			// the inputs: the request stops at its receive
			if ((request->req_flags & req_active) && request->req_operation == Request::req_receive)
			{
				USHORT number = 0;
				const Format* const format = stopped_at(request, number);
				std::string buffer(format->fmt_length, '\0');
				const unsigned params = format->fmt_count / 2;
				if (a.size() - 2 != params)
					throw std::runtime_error("the request takes " + std::to_string(params) + " parameter(s), got " + std::to_string(a.size() - 2));
				for (unsigned i = 0; i < params; i++)
				{
					dsc to = format->fmt_desc[2 * i];
					to.dsc_address = (UCHAR*) buffer.data() + (IPTR) to.dsc_address;
					SSHORT* const flag = (SSHORT*) (buffer.data() + (IPTR) format->fmt_desc[2 * i + 1].dsc_address);
					const fccxx::Val& arg = a[2 + i];
					if (!arg)
					{
						*flag = -1;
						continue;
					}
					dsc from;
					from.makeText((USHORT) arg->size(), ttype_utf8, (UCHAR*) arg->data());
					MOV_move(tdbb, &from, &to);
				}
				EXE_send(tdbb, request, number, format->fmt_length, buffer.data());
			}
			else if (a.size() > 2)
				throw std::runtime_error("the request takes no parameters, got " + std::to_string(a.size() - 2));

			// the outputs: every message it sends until it ends
			for (unsigned guard = 0; guard < 1000000 && run_to_send(tdbb, request); guard++)
			{
				USHORT number = 0;
				const Format* const format = stopped_at(request, number);
				std::string buffer(format->fmt_length, '\0');
				EXE_receive(tdbb, request, number, format->fmt_length, buffer.data());
				lines += std::to_string(number) + ":";
				for (unsigned i = 0; i < format->fmt_count; i += 2)
				{
					dsc value = format->fmt_desc[i];
					value.dsc_address = (UCHAR*) buffer.data() + (IPTR) value.dsc_address;
					if (i)
						lines += "|";
					if (i + 1 < format->fmt_count &&
						*(const SSHORT*) (buffer.data() + (IPTR) format->fmt_desc[i + 1].dsc_address))
					{
						lines += "<null>";
					}
					else
						lines += text_of(tdbb, value);
				}
				lines += "\n";
			}
			EXE_unwind(tdbb, request);
			return lines;
		});
	}
	catch (...)
	{
		FbLocalStatus st2;
		jr->free(&st2);
		throw;
	}
	jr->free(&st);
	return out;
}
