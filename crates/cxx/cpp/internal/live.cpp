// live.cpp - ENGINE-INTERNAL C++ WITH A LIVE CONTEXT: the data-page
// manager, the B-tree and the optimizer of the engine code linked into
// this process, over a database it attached itself (../fc_cxx_engine.h).
#include "../fc_cxx_engine.h"
#include "../common/classes/ClumpletWriter.h"
#include "../jrd/btr.h"
#include "../jrd/btn.h"
#include "../jrd/btr_proto.h"
#include "../jrd/cch_proto.h"
#include "../jrd/dpm_proto.h"
#include "../jrd/met.h"
#include "../jrd/ods.h"
#include "../jrd/req.h"
#include "../jrd/vio_proto.h"
#include "../jrd/Record.h"
#include "../common/utils_proto.h"
#include <cstdlib>
#include <unistd.h>

using namespace Jrd;
using namespace Firebird;
using namespace Ods;

#ifndef FC_FIREBIRD_ROOT
#define FC_FIREBIRD_ROOT "/opt/firebird"
#endif

static void check(FbLocalStatus& st)
{
	if (st->getState() & IStatus::STATE_ERRORS)
		status_exception::raise(&st);
}

Jrd::JAttachment* fccxx::attach_linked_engine(const std::string& database)
{
	// the linked engine's root (firebird.conf, intl, messages, tzdata) is
	// the installed Firebird's, as the client library's is - not the
	// directory of the test binary, which is what a relocatable build
	// would take
	setenv("FIREBIRD", FC_FIREBIRD_ROOT, 0);
	FbLocalStatus st;
	ClumpletWriter dpb(ClumpletReader::dpbList, MAX_DPB_SIZE);
	dpb.insertString(isc_dpb_user_name, "SYSDBA", 6);
	dpb.insertString(isc_dpb_lc_ctype, "UTF8", 4);
	RefPtr<JProvider> prov(REF_NO_INCR, JProvider::getInstance());
	// The engine takes the file's flock without waiting, and a flock lasts
	// until the LAST copy of its descriptor is closed. A test on another
	// thread that starts gfix or isql holds such a copy between its fork and
	// its exec, so the file just detached is "already opened" for a moment:
	// that one error is waited out, for two seconds at most.
	for (int turn = 0; ; ++turn)
	{
		JAttachment* att = prov->attachDatabase(&st, database.c_str(), dpb.getBufferLength(), dpb.getBuffer());
		if (turn >= 200 || !(st->getState() & IStatus::STATE_ERRORS) ||
			!fb_utils::containsErrorCode(st->getErrors(), isc_already_opened))
		{
			check(st);
			return att;
		}
		st->init();
		usleep(10000);
	}
}

fccxx::Live::Live(const std::string& database)
{
	att = attach_linked_engine(database);
	FbLocalStatus st;
	tra = att->startTransaction(&st, 0, NULL);
	if (st->getState() & IStatus::STATE_ERRORS)
	{
		FbLocalStatus st2;
		att->detach(&st2);
		status_exception::raise(&st);
	}
}

fccxx::Live::~Live()
{
	FbLocalStatus st;
	if (tra)
	{
		tra->rollback(&st);
		if (st->getState() & IStatus::STATE_ERRORS)
			tra->release();
	}
	if (att)
	{
		att->detach(&st);
		if (st->getState() & IStatus::STATE_ERRORS)
			att->release();
	}
}

// for Rust's Engine::linked: the same handle fc_cxx_query runs statements on
extern "C" void* fc_cxx_attach_linked(const char* db, char** err)
{
	try
	{
		return new FcCxxAtt{fccxx::attach_linked_engine(db)};
	}
	catch (const Firebird::Exception& e)
	{
		const std::string m = fccxx::engine_error(e);
		*err = (char*) malloc(m.size() + 1);
		memcpy(*err, m.c_str(), m.size() + 1);
		return NULL;
	}
}

static Cached::Relation* relation(thread_db* tdbb, long long id)
{
	Cached::Relation* rel = MetadataCache::ensureRelation(tdbb, (MetaId) id);
	if (!rel)
		throw std::runtime_error("no relation with id " + std::to_string(id));
	return rel;
}

// database, relation id -> DPM_data_pages: the relation's data pages, as
// the data-page manager counts them off its pointer pages
FC_CXX_INTERNAL_SNIPPET(live_data_pages, "live.data_pages")
{
	fccxx::Live live(fccxx::need(a, 0));
	const long long id = fccxx::need_int(a, 1);
	return live.with([&](thread_db* tdbb) {
		return std::to_string(DPM_data_pages(tdbb, relation(tdbb, id)));
	});
}

// database, relation id, index id -> every leaf entry of the index, in
// leaf order, `KEYHEX:record number` comma separated. The pages come
// through the engine's page cache (CCH), the nodes through IndexNode, the
// walk is BTR_selectivity's.
FC_CXX_INTERNAL_SNIPPET(live_btr_keys, "live.btr_keys")
{
	fccxx::Live live(fccxx::need(a, 0));
	const long long relId = fccxx::need_int(a, 1);
	const long long id = fccxx::need_int(a, 2);
	return live.with([&](thread_db* tdbb) {
		Cached::Relation* rel = relation(tdbb, relId);
		RelationPages* relPages = rel->getPages(tdbb);
		WIN window(relPages->rel_pg_space_id, relPages->rel_index_root);
		const index_root_page* root = BTR_fetch_root("fire-crab-cxx", tdbb, &window);
		if (id >= root->irt_count || !root->irt_rpt[id].getRoot())
		{
			CCH_RELEASE(tdbb, &window);
			throw std::runtime_error("no index " + std::to_string(id) + " on relation " + std::to_string(relId));
		}
		ULONG page = root->irt_rpt[id].getRoot();
		btree_page* bucket = (btree_page*) CCH_HANDOFF(tdbb, &window, page, LCK_read, pag_index);
		UCHAR* pointer = bucket->btr_nodes + bucket->btr_jump_size;
		while (bucket->btr_level)
		{
			IndexNode pageNode;
			pageNode.readNode(pointer, false);
			bucket = (btree_page*) CCH_HANDOFF(tdbb, &window, pageNode.pageNumber, LCK_read, pag_index);
			pointer = bucket->btr_nodes + bucket->btr_jump_size;
			page = pageNode.pageNumber;
		}
		std::string out, key;
		IndexNode node;
		while (page)
		{
			pointer = node.readNode(pointer, true);
			while (!node.isEndBucket && !node.isEndLevel)
			{
				key.resize(node.prefix);
				key.append((const char*) node.data, node.length);
				if (!out.empty())
					out += ",";
				out += fccxx::hex(key) + ":" + std::to_string((long long) node.recordNumber.getValue());
				pointer = node.readNode(pointer, true);
			}
			if (node.isEndLevel || !(page = bucket->btr_sibling))
				break;
			bucket = (btree_page*) CCH_HANDOFF_TAIL(tdbb, &window, page, LCK_read, pag_index);
			pointer = bucket->btr_nodes + bucket->btr_jump_size;
		}
		CCH_RELEASE_TAIL(tdbb, &window);
		return out;
	});
}

// database, statement -> the optimizer's plan for it (the linked engine
// compiles the statement; `detailed` = the explained form)
FC_CXX_INTERNAL_SNIPPET(live_plan, "live.plan")
{
	fccxx::Live live(fccxx::need(a, 0));
	const bool detailed = a.size() > 2 && a[2] && *a[2] == "detailed";
	FbLocalStatus st;
	JStatement* stmt = live.att->prepare(&st, live.tra, 0, fccxx::need(a, 1).c_str(), 3, 0);
	check(st);
	const char* plan = stmt->getPlan(&st, detailed);
	std::string out = plan ? plan : "";
	FbLocalStatus st2;
	stmt->free(&st2);
	check(st);
	while (!out.empty() && (out[0] == '\n' || out[0] == ' '))
		out.erase(0, 1);
	return out;
}

// database, relation id -> every record the snapshot sees, in the engine's
// own table scan (FullTableScan: VIO_next_record = DPM_next + the version
// chase + VIO_data), one a line:
//     <record number>:<transaction>:<format>:<the record's bytes, hex>
FC_CXX_INTERNAL_SNIPPET(live_records, "live.records")
{
	fccxx::Live live(fccxx::need(a, 0));
	const long long id = fccxx::need_int(a, 1);
	return live.with([&](thread_db* tdbb) {
		relation(tdbb, id);		// "no relation with id" for one that is not there
		jrd_rel* const rel = MetadataCache::getVersioned<Cached::Relation>(tdbb, (MetaId) id, CacheFlag::AUTOCREATE);
		if (!rel)
			throw std::runtime_error("relation " + std::to_string(id) + " has no current version");

		record_param rpb;
		rpb.rpb_relation = rel;
		rpb.getWindow(tdbb).win_flags = 0;
		rpb.rpb_number.setValue(BOF_NUMBER);

		jrd_tra* const transaction = tdbb->getTransaction();
		MemoryPool* const pool = tdbb->getDefaultPool();
		std::string out;
		while (VIO_next_record(tdbb, &rpb, transaction, pool, DPM_next_all, nullptr))
		{
			const Record* const record = rpb.rpb_record;
			out += std::to_string(rpb.rpb_number.getValue()) + ":" + std::to_string(rpb.rpb_transaction_nr) + ":" +
				std::to_string(rpb.rpb_format_number) + ":" +
				fccxx::hex(std::string((const char*) record->getData(), record->getLength())) + "\n";
		}
		delete rpb.rpb_record;
		return out;
	});
}
