// internal_support.cpp - compiled with the engine-internal snippets only
// (FIREBIRD_BUILD set): the engine's text for one of its own exceptions.
#include "fc_cxx_internal.h"
#include "../common/classes/fb_string.h"
#include "../yvalve/gds_proto.h"

std::string fccxx::engine_error(const Firebird::Exception& e)
{
	Firebird::StaticStatusVector st;
	e.stuffException(st);
	std::string out;
	char buf[1024];
	const ISC_STATUS* p = st.begin();
	while (fb_interpret(buf, sizeof buf, &p))
	{
		if (!out.empty())
			out += " -";
		out += buf;
	}
	return out.empty() ? std::string("an engine exception with an empty status") : out;
}

// A BUGCHECK WITH NO DATABASE. The engine's ERR_bugcheck and its kin mark
// the DATABASE of the current thread as damaged before they raise; a
// snippet has neither, and that was a NULL dereference. The link wraps
// them (build.rs, -Wl,--wrap=...) so every call from the engine's objects
// lands here and is an ordinary error of the snippet, naming the check.
#define FC_WRAP(sym) __wrap_##sym
extern "C" {
[[noreturn]] void FC_WRAP(_Z12ERR_bugcheckiPKci)(int number, const char* file, int line)
{
	const char* base = file ? strrchr(file, '/') : NULL;
	throw std::runtime_error("engine BUGCHECK " + std::to_string(number) +
		(file ? std::string(" (") + (base ? base + 1 : file) + ":" + std::to_string(line) + ")" : std::string()));
}
[[noreturn]] void FC_WRAP(_Z17ERR_soft_bugcheckiPKci)(int number, const char* file, int line)
{
	FC_WRAP(_Z12ERR_bugcheckiPKci)(number, file, line);
}
[[noreturn]] void FC_WRAP(_Z16ERR_bugcheck_msgPKc)(const char* msg)
{
	throw std::runtime_error(std::string("engine BUGCHECK: ") + (msg ? msg : ""));
}
[[noreturn]] void FC_WRAP(_Z11ERR_corrupti)(int number)
{
	throw std::runtime_error("engine CORRUPT " + std::to_string(number));
}
[[noreturn]] void FC_WRAP(_Z9ERR_errori)(int number)
{
	throw std::runtime_error("engine ERROR " + std::to_string(number));
}
}
