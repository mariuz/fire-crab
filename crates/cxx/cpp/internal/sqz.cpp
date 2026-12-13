// sqz.cpp - ENGINE-INTERNAL C++: src/jrd/sqz.cpp, the record compressor
// and the record-version differences, compiled from the Firebird source
// tree and linked with the engine's own objects.
//
// Built only when FIREBIRD_BUILD names a configured and built Firebird
// tree (qa/fbsrc-build.sh makes one). See ../fc_cxx_internal.h.
#include "../fc_cxx_internal.h"
#include "../jrd/sqz.h"

using namespace Jrd;

static fccxx::Val pack_with(const fccxx::Args& a, bool longRuns, bool unpacked, bool tag)
{
	const std::string in = fccxx::unhex(fccxx::need(a, 0));
	Compressor c(*getDefaultMemoryPool(), longRuns, unpacked, (ULONG) in.size(), (const UCHAR*) in.data());
	std::string out(c.getPackedLength(), '\0');
	c.pack((const UCHAR*) in.data(), (UCHAR*) out.data());
	if (tag)
		return std::string(c.isPacked() ? "P:" : "U:") + fccxx::hex(out);
	return fccxx::hex(out);
}

// record bytes (hex) -> the engine's COMPRESSED stream (hex), long runs
// allowed: what Compressor::unpack reads back
FC_CXX_INTERNAL_SNIPPET(sqz_pack, "sqz.pack")
{
	return pack_with(a, true, false, false);
}

// ...as the engine packs for a reader that knows no long runs
FC_CXX_INTERNAL_SNIPPET(sqz_pack_classic, "sqz.pack.classic")
{
	return pack_with(a, false, false, false);
}

// ...and what the engine would actually STORE: `P:` and the stream, or
// `U:` and the record itself when compressing it gains nothing (the
// record header then says so, rhd_not_packed)
FC_CXX_INTERNAL_SNIPPET(sqz_store, "sqz.store")
{
	return pack_with(a, true, true, true);
}

// compressed bytes (hex) -> the record (hex)
FC_CXX_INTERNAL_SNIPPET(sqz_unpack, "sqz.unpack")
{
	const std::string in = fccxx::unhex(fccxx::need(a, 0));
	const ULONG n = Compressor::getUnpackedLength((ULONG) in.size(), (const UCHAR*) in.data());
	std::string out(n, '\0');
	const UCHAR* end = Compressor::unpack((ULONG) in.size(), (const UCHAR*) in.data(), n, (UCHAR*) out.data());
	out.resize(end - (const UCHAR*) out.data());
	return fccxx::hex(out);
}

// two record images (hex, hex) -> the differences the engine stores for a
// back version (hex); NULL when they do not fit and the engine stores the
// whole record instead
FC_CXX_INTERNAL_SNIPPET(diff_make, "diff.make")
{
	const std::string r1 = fccxx::unhex(fccxx::need(a, 0));
	const std::string r2 = fccxx::unhex(fccxx::need(a, 1));
	Difference d;
	const ULONG n = d.make((ULONG) r1.size(), (const UCHAR*) r1.data(), (ULONG) r2.size(), (const UCHAR*) r2.data());
	if (!n)
		return fccxx::null();
	return fccxx::hex(std::string((const char*) d.getData(), n));
}

// differences (hex), the record they apply to (hex) -> the other record (hex)
FC_CXX_INTERNAL_SNIPPET(diff_apply, "diff.apply")
{
	const std::string diff = fccxx::unhex(fccxx::need(a, 0));
	std::string rec = fccxx::unhex(fccxx::need(a, 1));
	Difference d;
	if (diff.size() > d.getCapacity())
		throw std::runtime_error("differences longer than the engine's 1024 bytes");
	memcpy(d.getData(), diff.data(), diff.size());
	const size_t have = rec.size();
	rec.resize(65535);
	const ULONG n = d.apply((ULONG) diff.size(), (ULONG) rec.size(), (UCHAR*) rec.data());
	(void) have;
	rec.resize(n);
	return fccxx::hex(rec);
}
