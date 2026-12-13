// util.cpp - the client library's IUtil pieces: dates, times, DECFLOAT and
// INT128 text. This is the engine's own code (NoThrowTimeStamp, DecFloat,
// Int128 behind IUtil), reached without a database.
#include "../fc_cxx.h"
#include <cstdio>
#include <cstring>

using namespace Firebird;

// days since 17 November 1858 -> YYYY-MM-DD
FC_CXX_SNIPPET(date_decode, "date.render")
{
	unsigned y, m, d;
	fccxx::util()->decodeDate((ISC_DATE) fccxx::need_int(a, 0), &y, &m, &d);
	char b[32];
	snprintf(b, sizeof b, "%04u-%02u-%02u", y, m, d);
	return std::string(b);
}

// year, month, day -> days since 17 November 1858
FC_CXX_SNIPPET(date_encode, "date.encode")
{
	ISC_DATE n = fccxx::util()->encodeDate((unsigned) fccxx::need_int(a, 0),
		(unsigned) fccxx::need_int(a, 1), (unsigned) fccxx::need_int(a, 2));
	return std::to_string((long long) n);
}

// 1/10000 s since midnight -> HH:MM:SS.ffff
FC_CXX_SNIPPET(time_decode, "time.render")
{
	unsigned h, m, s, f;
	fccxx::util()->decodeTime((ISC_TIME) fccxx::need_int(a, 0), &h, &m, &s, &f);
	char b[32];
	snprintf(b, sizeof b, "%02u:%02u:%02u.%04u", h, m, s, f);
	return std::string(b);
}

// text -> DECFLOAT(34) -> text
FC_CXX_SNIPPET(dec34_canon, "dec34.canon")
{
	ThrowStatusWrapper st(fccxx::master()->getStatus());
	IDecFloat34* df = fccxx::util()->getDecFloat34(&st);
	FB_DEC34 v;
	df->fromString(&st, fccxx::need(a, 0).c_str(), &v);
	char b[IDecFloat34::STRING_SIZE];
	df->toString(&st, &v, sizeof b, b);
	return std::string(b);
}

// text -> DECFLOAT(16) -> text
FC_CXX_SNIPPET(dec16_canon, "dec16.canon")
{
	ThrowStatusWrapper st(fccxx::master()->getStatus());
	IDecFloat16* df = fccxx::util()->getDecFloat16(&st);
	FB_DEC16 v;
	df->fromString(&st, fccxx::need(a, 0).c_str(), &v);
	char b[IDecFloat16::STRING_SIZE];
	df->toString(&st, &v, sizeof b, b);
	return std::string(b);
}

// integer text, scale -> INT128 -> text at that scale ("12345", -2 -> 123.45)
FC_CXX_SNIPPET(int128_render, "int128.render")
{
	ThrowStatusWrapper st(fccxx::master()->getStatus());
	IInt128* i = fccxx::util()->getInt128(&st);
	FB_I128 v;
	i->fromString(&st, 0, fccxx::need(a, 0).c_str(), &v);
	char b[IInt128::STRING_SIZE];
	i->toString(&st, &v, (int) fccxx::need_int(a, 1), sizeof b, b);
	return std::string(b);
}

// the client library's version, "6.0.0.2182"-shaped
FC_CXX_SNIPPET(client_version, "client.version")
{
	unsigned v = fccxx::util()->getClientVersion();
	return std::to_string((v >> 8) & 0xff) + "." + std::to_string(v & 0xff);
}
