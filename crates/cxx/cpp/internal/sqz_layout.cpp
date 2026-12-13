// The layout and the run list of Jrd::Compressor - private members, read
// here by a test-only trick: the access keywords are defined away for
// this one file (after the standard headers), which does not move a
// member. crates/hybrid states the same offsets; a test holds them.
#include <cstddef>
#include <cstring>
#include <stdexcept>
#include <string>
#include <vector>
#include <atomic>
#include <memory>
#include <utility>
#include <algorithm>
#include <functional>
#include <new>
#include <type_traits>
#include <limits>
#include <mutex>
#define private public
#define protected public
#include "../fc_cxx_internal.h"
#include "../jrd/sqz.h"
#undef private
#undef protected

using namespace Jrd;

// -> "m_runs,m_runs.count,m_runs.data,m_length,sizeof(Compressor),sizeof(run)"
FC_CXX_INTERNAL_SNIPPET(sqz_layout, "sqz.layout")
{
	(void) a;
	const size_t runs = offsetof(Compressor, m_runs);
	typedef Firebird::HalfStaticArray<int, 256> Runs;
	return std::to_string(runs) + "," + std::to_string(runs + offsetof(Runs, count)) + "," +
		std::to_string(runs + offsetof(Runs, data)) + "," + std::to_string(offsetof(Compressor, m_length)) + "," +
		std::to_string(sizeof(Compressor)) + "," + std::to_string(sizeof(int));
}

// record bytes (hex) -> "<packed length>:<the constructor's run list>", as
// the engine would store the record (long runs and raw storage allowed;
// no runs = stored raw)
FC_CXX_INTERNAL_SNIPPET(sqz_runs, "sqz.runs")
{
	const std::string in = fccxx::unhex(fccxx::need(a, 0));
	Compressor c(*getDefaultMemoryPool(), true, true, (ULONG) in.size(), (const UCHAR*) in.data());
	std::string out = std::to_string(c.getPackedLength()) + ":";
	for (FB_SIZE_T i = 0; i < c.m_runs.getCount(); i++)
		out += (i ? "," : "") + std::to_string(c.m_runs[i]);
	return out;
}

// compressed bytes (hex) -> Compressor::getUnpackedLength
FC_CXX_INTERNAL_SNIPPET(sqz_unpacked_length, "sqz.unpacked_length")
{
	const std::string in = fccxx::unhex(fccxx::need(a, 0));
	return std::to_string(Compressor::getUnpackedLength((ULONG) in.size(), (const UCHAR*) in.data()));
}
