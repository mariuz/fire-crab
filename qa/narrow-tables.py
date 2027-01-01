#!/usr/bin/env python3
"""Writes crates/ods/src/narrow.txt: the tables of the engine's narrow
collations (src/intl/collations/*.h), a line each.

    qa/narrow-tables.py <firebird>/src > crates/ods/src/narrow.txt

A line is `<collation> <family> <reverse> <order> <upper> <lower> <expand>.
<compress>.`, the tables in hex. An entry of the order is a primary, a
secondary, and a tertiary with IsExpand (40) and IsCompress (80) in one byte;
an expansion is the character and the second of what it stands for; a
compression is the pair and its entry. Needs g++: the headers are C++ whose
weights are constant expressions.
"""
import pathlib, re, subprocess, sys, tempfile

src = pathlib.Path(sys.argv[1]).resolve()
inits = {}
for f in sorted((src / 'intl').glob('lc_*.cpp')):
    text = f.read_text(encoding='latin-1')
    for m in re.finditer(r'TEXTTYPE_ENTRY\d? ?\((\w+_init)\)\s*\{(.*?)\n\}', text, re.S):
        header = re.search(r'#include "\.\./intl/collations/(\w+\.h)"', m[2])
        family = re.search(r'return (FAMILY1|LC_NARROW_family3)\(\w+,(?: \w+,)? (\w+), ([\w| ]+),', m[2])
        if header:
            inits[m[1]] = (header[1], '1' if family[1] == 'FAMILY1' else '3', family[3])
listed = re.findall(r'\{"(\w+)", "(\w+)", (\w+)\}', (src / 'intl/ld.cpp').read_text(encoding='latin-1'))
out = ['#include "firebird.h"', '#include "../intl/ldcommon.h"', '#include <stdio.h>',
       'static void entry(const SortOrderTblEntry& e) { printf("%02x%02x%02x", e.Primary, e.Secondary, e.Tertiary | e.IsExpand << 6 | e.IsCompress << 7); }',
       'static void bytes(const BYTE* p, int n) { putchar(\' \'); for (int i = 0; i < n; ++i) printf("%02x", p[i]); }']
calls = []
for n, (charset, name, init) in enumerate(listed):
    if init not in inits:
        continue
    header, family, flags = inits[init]
    out.append(f'''namespace n{n} {{
#include "../intl/collations/{header}"
void put() {{
	printf("{name} {family} %d ", (({flags}) & REVERSE) ? 1 : 0);
	for (int i = 0; i < 256; ++i) entry(NoCaseOrderTbl[i]);
	bytes(ToUpperConversionTbl, 256);
	bytes(ToLowerConversionTbl, 256);
	putchar(' ');
	for (const ExpandChar* e = ExpansionTbl; e->Ch; ++e) printf("%02x%02x", e->Ch, e->ExpCh2);
	printf(". ");
	for (const CompressPair* c = CompressTbl; c->CharPair[0]; ++c) {{ printf("%02x%02x", c->CharPair[0], c->CharPair[1]); entry(c->NoCaseWeight); }}
	printf(".\\n");
}}
}}''')
    calls.append(f'n{n}::put();')
out.append('int main() { ' + ' '.join(calls) + ' }')
with tempfile.TemporaryDirectory() as d:
    p = pathlib.Path(d)
    (p / 't.cpp').write_text('\n'.join(out))
    subprocess.run(['g++', '-std=c++17', '-w', '-fpermissive', '-DLINUX', '-DAMD64', f'-I{src}/include', f'-I{src}/include/gen',
                    f'-I{src}/intl', f'-I{src}/common', f'-I{src}', *sys.argv[2:], str(p / 't.cpp'), '-o', str(p / 't')], check=True)
    sys.stdout.write(subprocess.run([str(p / 't')], check=True, capture_output=True, text=True).stdout)
