// bridge.cpp - the C side of fire-crab-cxx: Firebird's C++ inside a Rust
// process.
//
// Three things cross here, all as plain C:
//   fc_cxx_call    a registered C++ snippet, by name, text in / text out
//   fc_cxx_attach  the EMBEDDED engine, in this process (no server)
//   fc_cxx_query   one statement on it, every column coerced to VARCHAR
// Every string handed back is malloc'ed and freed with fc_cxx_free.
#include "fc_cxx.h"
#include <cstdlib>
#include <cstring>
#include <map>
#include <stdexcept>

using namespace Firebird;

namespace fccxx
{
static std::map<std::string, Fn>& registry()
{
	static std::map<std::string, Fn> r;
	return r;
}

Reg::Reg(const char* name, Fn fn) { registry()[name] = fn; }

IMaster* master()
{
	static IMaster* m = fb_get_master_interface();
	return m;
}

IUtil* util() { return master()->getUtilInterface(); }

const std::string& need(const Args& a, size_t i)
{
	if (i >= a.size() || !a[i])
		throw std::runtime_error("argument " + std::to_string(i + 1) + " is missing or NULL");
	return *a[i];
}

long long need_int(const Args& a, size_t i)
{
	const std::string& s = need(a, i);
	size_t used = 0;
	long long v = std::stoll(s, &used);
	if (used != s.size())
		throw std::runtime_error("argument " + std::to_string(i + 1) + " is not an integer: " + s);
	return v;
}
}

static char* dup(const std::string& s)
{
	char* p = (char*) malloc(s.size() + 1);
	memcpy(p, s.data(), s.size());
	p[s.size()] = 0;
	return p;
}

// the engine's own text for a status vector, its gds codes in front:
// "[335544321,335544842] arithmetic exception, ..."
static std::string status_text(IStatus* st)
{
	std::string codes;
	const intptr_t* v = st->getErrors();
	for (; v && v[0] != isc_arg_end; v += (v[0] == isc_arg_cstring ? 3 : 2))
	{
		if (v[0] == isc_arg_gds)
		{
			if (!codes.empty())
				codes += ",";
			codes += std::to_string((long long) v[1]);
		}
	}
	char buf[4096];
	unsigned n = fccxx::util()->formatStatus(buf, sizeof(buf), st);
	std::string text(buf, n);
	for (char& c : text)
		if (c == '\n')
			c = ' ';
	return "[" + codes + "] " + text;
}

extern "C" {

void fc_cxx_free(void* p) { free(p); }

// the registered snippet names, one per line
char* fc_cxx_names()
{
	std::string s;
	for (auto& kv : fccxx::registry())
		s += kv.first + "\n";
	return dup(s);
}

// 0: *out is the answer   1: the answer is NULL   -1: *err   -2: no such snippet
int fc_cxx_call(const char* name, int argc, const char* const* argv, const size_t* lens,
	char** out, size_t* outlen, char** err)
{
	auto it = fccxx::registry().find(name);
	if (it == fccxx::registry().end())
		return -2;
	fccxx::Args a;
	for (int i = 0; i < argc; i++)
		a.push_back(argv[i] ? fccxx::Val(std::string(argv[i], lens[i])) : std::nullopt);
	try
	{
		fccxx::Val r = it->second(a);
		if (!r)
			return 1;
		*out = dup(*r);
		*outlen = r->size();
		return 0;
	}
	catch (const FbException& e)
	{
		*err = dup(status_text(e.getStatus()));
	}
	catch (const std::exception& e)
	{
		*err = dup(e.what());
	}
	return -1;
}

struct FcCxxAtt
{
	IAttachment* att;
};

// attach the EMBEDDED engine to a database file (create it when asked)
void* fc_cxx_attach(const char* db, int create, char** err)
{
	IMaster* m = fccxx::master();
	ThrowStatusWrapper st(m->getStatus());
	try
	{
		IProvider* prov = m->getDispatcher();
		IXpbBuilder* dpb = fccxx::util()->getXpbBuilder(&st, IXpbBuilder::DPB, NULL, 0);
		dpb->insertString(&st, isc_dpb_user_name, "SYSDBA");
		dpb->insertString(&st, isc_dpb_lc_ctype, "UTF8");
		// only the engine in this process: never a server that happens to listen
		dpb->insertString(&st, isc_dpb_config, "Providers=Engine14");
		IAttachment* att = create
			? prov->createDatabase(&st, db, dpb->getBufferLength(&st), dpb->getBuffer(&st))
			: prov->attachDatabase(&st, db, dpb->getBufferLength(&st), dpb->getBuffer(&st));
		dpb->dispose();
		prov->release();
		return new FcCxxAtt{att};
	}
	catch (const FbException& e)
	{
		*err = dup(status_text(e.getStatus()));
		return NULL;
	}
}

void fc_cxx_detach(void* h)
{
	FcCxxAtt* a = (FcCxxAtt*) h;
	if (!a)
		return;
	CheckStatusWrapper st(fccxx::master()->getStatus());
	a->att->detach(&st);
	if (st.getState() & IStatus::STATE_ERRORS)
		a->att->release();
	delete a;
}

static void put32(std::string& s, int v) { s.append((const char*) &v, 4); }

// One statement in its own transaction (committed; rolled back on error).
// *out: i32 column count, then per column i32 length + name, then per row a
// byte 1 and per field i32 length (-1 = NULL) + bytes; a byte 0 ends it.
int fc_cxx_query(void* h, const char* sql, char** out, size_t* outlen, char** err)
{
	FcCxxAtt* a = (FcCxxAtt*) h;
	ThrowStatusWrapper st(fccxx::master()->getStatus());
	ITransaction* tra = NULL;
	IStatement* stmt = NULL;
	IResultSet* rs = NULL;
	IMessageMetadata* om = NULL;
	IMessageMetadata* cm = NULL;
	std::string res;
	int rc = 0;
	try
	{
		tra = a->att->startTransaction(&st, 0, NULL);
		stmt = a->att->prepare(&st, tra, 0, sql, 3, IStatement::PREPARE_PREFETCH_METADATA);
		om = stmt->getOutputMetadata(&st);
		unsigned n = om->getCount(&st);
		put32(res, (int) n);
		std::string buf;
		if (n)
		{
			IMetadataBuilder* b = om->getBuilder(&st);
			for (unsigned i = 0; i < n; i++)
			{
				const char* nm = om->getAlias(&st, i);
				put32(res, (int) strlen(nm));
				res += nm;
				// OCTETS stays bytes; everything else arrives as UTF8 text
				bool octets = (om->getType(&st, i) == SQL_TEXT || om->getType(&st, i) == SQL_VARYING)
					&& om->getCharSet(&st, i) == 1;
				b->setType(&st, i, SQL_VARYING);
				b->setLength(&st, i, 32765);
				b->setCharSet(&st, i, octets ? 1 : 4);
			}
			cm = b->getMetadata(&st);
			b->release();
			buf.resize(cm->getMessageLength(&st));
		}
		auto row = [&]() {
			res.push_back(1);
			for (unsigned i = 0; i < n; i++)
			{
				if (*(short*) (buf.data() + cm->getNullOffset(&st, i)))
				{
					put32(res, -1);
					continue;
				}
				const char* p = buf.data() + cm->getOffset(&st, i);
				unsigned short len = *(const unsigned short*) p;
				put32(res, len);
				res.append(p + 2, len);
			}
		};
		if (stmt->getFlags(&st) & IStatement::FLAG_HAS_CURSOR)
		{
			rs = stmt->openCursor(&st, tra, NULL, NULL, cm, 0);
			while (rs->fetchNext(&st, buf.data()) == IStatus::RESULT_OK)
				row();
			rs->close(&st);
			rs = NULL;
		}
		else
		{
			ITransaction* t2 = stmt->execute(&st, tra, NULL, NULL, cm, n ? buf.data() : NULL);
			if (t2 != tra)
				tra = t2; // COMMIT / ROLLBACK / SET TRANSACTION as a statement
			if (n)
				row();
		}
		res.push_back(0);
		stmt->free(&st);
		stmt = NULL;
		if (tra)
		{
			tra->commit(&st);
			tra = NULL;
		}
		*out = (char*) malloc(res.size());
		memcpy(*out, res.data(), res.size());
		*outlen = res.size();
	}
	catch (const FbException& e)
	{
		*err = dup(status_text(e.getStatus()));
		rc = -1;
	}
	CheckStatusWrapper cs(fccxx::master()->getStatus());
	if (rs)
		rs->release();
	if (stmt)
		stmt->release();
	if (tra)
	{
		tra->rollback(&cs);
		if (cs.getState() & IStatus::STATE_ERRORS)
			tra->release();
	}
	if (cm)
		cm->release();
	if (om)
		om->release();
	return rc;
}

} // extern "C"
