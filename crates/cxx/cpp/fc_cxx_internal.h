// fc_cxx_internal.h - for a snippet that includes ENGINE-INTERNAL headers
// (src/jrd, src/common, src/dsql ...) and is linked with the engine's own
// objects. Such a file lives in cpp/internal/ and starts with
//
//     #include "../fc_cxx_internal.h"
//     #include "../jrd/sqz.h"            // any header of the source tree
//
// It is compiled the way the engine is (C++20, no RTTI, the platform
// defines of the configured tree), so it sees every class as the engine
// does. Engine exceptions (Firebird::Exception - status_exception,
// BadAlloc, a BUGCHECK) are turned into the snippet's Err, with the
// engine's text.
#pragma once
#include "firebird.h"
#include "../common/classes/alloc.h"
#include "../common/StatusArg.h"
#include "fb_exception.h"
#include "fc_cxx.h"
#include <cstring>
#include <stdexcept>

namespace fccxx
{
// the engine's text of the exception being handled
std::string engine_error(const Firebird::Exception& e);

inline std::string unhex(const std::string& s)
{
	if (s.size() % 2)
		throw std::runtime_error("not hex: an odd number of digits");
	auto v = [](char c) -> int {
		if (c >= '0' && c <= '9') return c - '0';
		if (c >= 'a' && c <= 'f') return c - 'a' + 10;
		if (c >= 'A' && c <= 'F') return c - 'A' + 10;
		throw std::runtime_error("not hex");
	};
	std::string out;
	for (size_t i = 0; i < s.size(); i += 2)
		out.push_back((char) (v(s[i]) * 16 + v(s[i + 1])));
	return out;
}

inline std::string hex(const std::string& b)
{
	static const char* d = "0123456789ABCDEF";
	std::string out;
	for (unsigned char c : b)
	{
		out.push_back(d[c >> 4]);
		out.push_back(d[c & 15]);
	}
	return out;
}
}

#define FC_CXX_INTERNAL_SNIPPET(ident, name) \
	static fccxx::Val ident##_body(const fccxx::Args& a); \
	static fccxx::Val ident(const fccxx::Args& a) \
	{ \
		try { return ident##_body(a); } \
		catch (const Firebird::Exception& e) { throw std::runtime_error(fccxx::engine_error(e)); } \
	} \
	static fccxx::Reg fc_cxx_reg_##ident(name, ident); \
	static fccxx::Val ident##_body([[maybe_unused]] const fccxx::Args& a)
