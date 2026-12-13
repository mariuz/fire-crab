// fc_cxx.h - what a C++ snippet sees.
//
// A SNIPPET is a piece of C++ that runs inside a Rust test process: it is
// compiled with the Firebird headers, linked with the Firebird client
// library (and through it, the embedded engine), and called from Rust by
// name with text arguments - `fire_crab_cxx::call("date.render", &[..])`.
//
//     #include "../fc_cxx.h"
//     FC_CXX_SNIPPET(my_piece, "my.piece")
//     {
//         if (!a[0]) return fccxx::null();          // a NULL argument
//         return std::to_string(a[0]->size());      // the answer, as text
//     }
//
// Drop the file in cpp/snippets/ and it is built in; nothing to register
// on the Rust side. A snippet that throws (a Firebird::FbException or a
// std::exception) is an Err on the Rust side, with the engine's message.
#pragma once
#include <firebird/Interface.h>
#include <optional>
#include <string>
#include <vector>

namespace fccxx
{
typedef std::optional<std::string> Val;
typedef std::vector<Val> Args;
typedef Val (*Fn)(const Args&);

struct Reg
{
	Reg(const char* name, Fn fn);
};

inline Val null() { return std::nullopt; }

// the client library's interfaces - the engine's own code, in this process
Firebird::IMaster* master();
Firebird::IUtil* util();

// argument i as text; throws when it is missing or NULL
const std::string& need(const Args& a, size_t i);
long long need_int(const Args& a, size_t i);
}

// an attachment as fc_cxx_query takes it: any IAttachment - the client
// library's (the embedded engine) or the engine code linked into this
// process (cpp/internal/live.cpp)
struct FcCxxAtt
{
	Firebird::IAttachment* att;
};

#define FC_CXX_SNIPPET(ident, name) \
	static fccxx::Val ident(const fccxx::Args& a); \
	static fccxx::Reg fc_cxx_reg_##ident(name, ident); \
	static fccxx::Val ident([[maybe_unused]] const fccxx::Args& a)
