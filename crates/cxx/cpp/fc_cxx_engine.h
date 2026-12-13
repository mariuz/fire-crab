// fc_cxx_engine.h - for an engine-internal snippet that needs a LIVE
// CONTEXT: a database attached by the engine code linked into this
// process, a transaction, and the thread_db every function under src/jrd
// takes first.
//
//     #include "../fc_cxx_engine.h"
//     #include "../jrd/dpm_proto.h"
//
//     FC_CXX_INTERNAL_SNIPPET(data_pages, "live.data_pages")
//     {
//         fccxx::Live live(fccxx::need(a, 0));          // the database file
//         return live.with([&](Jrd::thread_db* tdbb) {
//             auto* rel = Jrd::MetadataCache::get(tdbb)->lookupRelation(tdbb, id);
//             return std::to_string(DPM_data_pages(tdbb, rel));
//         });
//     }
//
// Inside `with` the thread is what an engine thread is inside a call: the
// attachment is locked, tdbb names the database, the attachment and the
// transaction, and the default pool is the database's - so the page cache
// (CCH_FETCH), the metadata cache, DPM, BTR, VIO, the lock manager and the
// optimizer are callable as they are from jrd.cpp.
#pragma once
#include "fc_cxx_internal.h"
#include "../jrd/jrd.h"
#include "../jrd/EngineInterface.h"
#include "../jrd/tra.h"

namespace fccxx
{
class Live
{
public:
	explicit Live(const std::string& database);
	~Live();
	Live(const Live&) = delete;
	Live& operator=(const Live&) = delete;

	Jrd::JAttachment* att = nullptr;
	Jrd::JTransaction* tra = nullptr;

	template <typename F>
	auto with(F f)
	{
		Firebird::FbLocalStatus st;
		Jrd::EngineContextHolder tdbb(&st, att, "fire-crab-cxx");
		tdbb->setTransaction(tra->getHandle());
		return f((Jrd::thread_db*) tdbb);
	}
};

// attach `database` with the engine code linked into this process
Jrd::JAttachment* attach_linked_engine(const std::string& database);
}
