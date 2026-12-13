// The engine's index NODE codec (src/jrd/btn.cpp, btn.h) as snippets - no
// database, no context: IndexNode is a plain struct.
#include "../fc_cxx_internal.h"
#include "../jrd/btn.h"
#include <cstddef>
using namespace Jrd;

// -> "nodePointer,prefix,length,pageNumber,data,recordNumber,isEndBucket,isEndLevel,sizeof"
// - the offsets fire-crab-hybrid states IndexNode with; a test holds them.
FC_CXX_INTERNAL_SNIPPET(btn_layout, "btn.layout")
{
	(void) a;
	return std::to_string(offsetof(IndexNode, nodePointer)) + "," + std::to_string(offsetof(IndexNode, prefix)) + "," +
		std::to_string(offsetof(IndexNode, length)) + "," + std::to_string(offsetof(IndexNode, pageNumber)) + "," +
		std::to_string(offsetof(IndexNode, data)) + "," + std::to_string(offsetof(IndexNode, recordNumber)) + "," +
		std::to_string(offsetof(IndexNode, isEndBucket)) + "," + std::to_string(offsetof(IndexNode, isEndLevel)) + "," +
		std::to_string(sizeof(IndexNode));
}

// leaf (0/1), kind (0 node, 1 end of level, 2 end of bucket), prefix,
// key suffix (hex), record number, page number
//   -> "<getNodeSize>:<the node as writeNode lays it down, hex>:<the same read back by readNode>"
FC_CXX_INTERNAL_SNIPPET(btn_node, "btn.node")
{
	const bool leaf = fccxx::need_int(a, 0) != 0;
	const long long kind = fccxx::need_int(a, 1);
	std::string suffix = fccxx::unhex(fccxx::need(a, 3));
	IndexNode node;
	node.setNode((USHORT) fccxx::need_int(a, 2), (USHORT) suffix.size(), RecordNumber(fccxx::need_int(a, 4)),
		(SLONG) fccxx::need_int(a, 5), kind == 2, kind == 1);
	if (kind == 1)
		node.setEndLevel();
	node.data = (UCHAR*) suffix.data();
	std::string page(suffix.size() + 64, '\xEE');
	const USHORT size = node.getNodeSize(leaf);
	const UCHAR* const end = node.writeNode((UCHAR*) page.data(), leaf);
	const size_t written = end - (const UCHAR*) page.data();
	IndexNode back;
	back.pageNumber = 0;	// readNode leaves it alone on a leaf page
	const UCHAR* const read_end = back.readNode((UCHAR*) page.data(), leaf);
	return std::to_string(size) + ":" + fccxx::hex(page.substr(0, written)) + ":" +
		std::to_string(back.prefix) + "," + std::to_string(back.length) + "," + std::to_string(back.recordNumber.getValue()) + "," +
		std::to_string(back.pageNumber) + "," + (back.isEndBucket ? "1" : "0") + (back.isEndLevel ? "1" : "0") + "," +
		std::to_string(read_end - (const UCHAR*) page.data());
}

// previous key (hex), key (hex) -> IndexNode::computePrefix
FC_CXX_INTERNAL_SNIPPET(btn_prefix, "btn.prefix")
{
	const std::string p = fccxx::unhex(fccxx::need(a, 0)), k = fccxx::unhex(fccxx::need(a, 1));
	return std::to_string(IndexNode::computePrefix((const UCHAR*) p.data(), (USHORT) p.size(), (const UCHAR*) k.data(), (USHORT) k.size()));
}

// -> "nodePointer,prefix,length,offset,data,sizeof" of IndexJumpNode
FC_CXX_INTERNAL_SNIPPET(btn_jump_layout, "btn.jump_layout")
{
	(void) a;
	return std::to_string(offsetof(IndexJumpNode, nodePointer)) + "," + std::to_string(offsetof(IndexJumpNode, prefix)) + "," +
		std::to_string(offsetof(IndexJumpNode, length)) + "," + std::to_string(offsetof(IndexJumpNode, offset)) + "," +
		std::to_string(offsetof(IndexJumpNode, data)) + "," + std::to_string(sizeof(IndexJumpNode));
}

// prefix, key data (hex), offset
//   -> "<getJumpNodeSize>:<the jump node as writeJumpNode lays it down, hex>:<prefix,length,offset,end as readJumpNode reads it back>"
FC_CXX_INTERNAL_SNIPPET(btn_jump, "btn.jump")
{
	std::string data = fccxx::unhex(fccxx::need(a, 1));
	IndexJumpNode jump;
	jump.prefix = (USHORT) fccxx::need_int(a, 0);
	jump.length = (USHORT) data.size();
	jump.offset = (USHORT) fccxx::need_int(a, 2);
	jump.data = (UCHAR*) data.data();
	std::string page(data.size() + 64, '\xEE');
	const USHORT size = jump.getJumpNodeSize();
	const UCHAR* const end = jump.writeJumpNode((UCHAR*) page.data());
	const size_t written = end - (const UCHAR*) page.data();
	IndexJumpNode back;
	const UCHAR* const read_end = back.readJumpNode((UCHAR*) page.data());
	return std::to_string(size) + ":" + fccxx::hex(page.substr(0, written)) + ":" +
		std::to_string(back.prefix) + "," + std::to_string(back.length) + "," + std::to_string(back.offset) + "," +
		std::to_string(read_end - (const UCHAR*) page.data());
}
