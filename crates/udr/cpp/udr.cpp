// udr.cpp - the UDR face of fire-crab-udr: FC_CALL, a function of the real
// Firebird engine whose body is Rust (crates/udr/src/lib.rs).
//
//   CREATE FUNCTION FC_CALL (NAME VARCHAR(63) CHARACTER SET UTF8,
//       A1 VARCHAR(2000) CHARACTER SET UTF8, A2 VARCHAR(2000) CHARACTER SET UTF8,
//       A3 VARCHAR(2000) CHARACTER SET UTF8)
//     RETURNS VARCHAR(2000) CHARACTER SET UTF8
//     EXTERNAL NAME 'fcudr!fc_call' ENGINE UDR;
//
// Built by qa/udr-build.sh: this file + libfire_crab_udr.a -> libfcudr.so.
#define FB_UDR_STATUS_TYPE ::Firebird::ThrowStatusWrapper
#include <firebird/UdrCppEngine.h>
#include <cstring>

using namespace Firebird;

extern "C" int fc_udr_call(const unsigned char* name, size_t name_len,
	const unsigned char* const* args, const size_t* lens, size_t argc,
	unsigned char* out, size_t cap, size_t* out_len);

namespace
{
const unsigned CS_UTF8 = 4;

FB_UDR_BEGIN_FUNCTION(fc_call)
	FB_UDR_MESSAGE(InMessage,
		(FB_INTL_VARCHAR(252, CS_UTF8), name)
		(FB_INTL_VARCHAR(8000, CS_UTF8), a1)
		(FB_INTL_VARCHAR(8000, CS_UTF8), a2)
		(FB_INTL_VARCHAR(8000, CS_UTF8), a3)
	);

	FB_UDR_MESSAGE(OutMessage,
		(FB_INTL_VARCHAR(8000, CS_UTF8), result)
	);

	FB_UDR_EXECUTE_FUNCTION
	{
		if (in->nameNull)
		{
			out->resultNull = FB_TRUE;
			return;
		}
		const unsigned char* args[3] = {
			in->a1Null ? NULL : (const unsigned char*) in->a1.str,
			in->a2Null ? NULL : (const unsigned char*) in->a2.str,
			in->a3Null ? NULL : (const unsigned char*) in->a3.str};
		const size_t lens[3] = {in->a1.length, in->a2.length, in->a3.length};
		unsigned char buf[8001];
		size_t n = 0;
		int rc = fc_udr_call((const unsigned char*) in->name.str, in->name.length, args, lens, 3,
			buf, 8000, &n);
		if (rc == 0)
		{
			out->resultNull = FB_FALSE;
			out->result.length = (ISC_USHORT) n;
			memcpy(out->result.str, buf, n);
		}
		else if (rc == 1)
			out->resultNull = FB_TRUE;
		else
		{
			// the Rust side's message, raised as the engine raises its own
			buf[n] = 0;
			const ISC_STATUS v[] = {isc_arg_gds, isc_random, isc_arg_string, (ISC_STATUS) buf, isc_arg_end};
			throw FbException(status, v);
		}
	}
FB_UDR_END_FUNCTION
}

FB_UDR_IMPLEMENT_ENTRY_POINT
