package main

import (
	"go/ast"
	"strings"
)

// writeChacha8BlockHookBody writes internal/chacha8rand's block in Rust:
// the four interleaved ChaCha8 blocks for seed and counter, in the layout
// of chacha8_generic.go's block_generic, which views buf as [16][4]uint32
// through unsafe.Pointer and does not translate. Row r of block i is word
// r*4+i of that view, and word w is the low (w even) or high half of
// buf[w/2], as on a little-endian machine, which is what the assembly and
// block_generic give on every architecture.
//
// Bridge debt: chacha8rand-block-hook in docs/bridge_debt.md. It goes when
// an unsafe.Pointer view of an array as another array type translates and
// block_generic is used.
func writeChacha8BlockHookBody(out *strings.Builder, fn *ast.FuncDecl, indent string) {
	seed := RustLocalIdent(functionParamName(fn, 0, "seed"))
	blocks := RustLocalIdent(functionParamName(fn, 1, "blocks"))
	counter := RustLocalIdent(functionParamName(fn, 2, "counter"))
	line := func(parts ...string) {
		out.WriteString(indent)
		for _, part := range parts {
			out.WriteString(part)
		}
		out.WriteString("\n")
	}
	var borrow, borrowMut strings.Builder
	WriteBorrowMethod(&borrow, false)
	WriteBorrowMethod(&borrowMut, true)
	line("let __seed: [u64; 4] = ", seed, borrow.String(), ".as_ref().copied().unwrap_or([0; 4]);")
	line("let __counter: u32 = ", counter, borrow.String(), ".as_ref().copied().unwrap_or(0);")
	line("let mut __w = [0u32; 64];")
	line("for __lane in 0..4 {")
	line("    // \"expand 32-byte k\", the seed, the counter, zeros.")
	line("    __w[__lane] = 0x61707865;")
	line("    __w[4 + __lane] = 0x3320646e;")
	line("    __w[8 + __lane] = 0x79622d32;")
	line("    __w[12 + __lane] = 0x6b206574;")
	line("    for __k in 0..8 {")
	line("        __w[16 + __k * 4 + __lane] = (__seed[__k / 2] >> (32 * (__k % 2))) as u32;")
	line("    }")
	line("    __w[48 + __lane] = __counter.wrapping_add(__lane as u32);")
	line("}")
	line("let __qr = |__x: &mut [u32; 16], __a: usize, __b: usize, __c: usize, __d: usize| {")
	for _, rot := range [][2]string{{"16", "12"}, {"8", "7"}} {
		line("    __x[__a] = __x[__a].wrapping_add(__x[__b]); __x[__d] ^= __x[__a]; __x[__d] = __x[__d].rotate_left(", rot[0], ");")
		line("    __x[__c] = __x[__c].wrapping_add(__x[__d]); __x[__b] ^= __x[__c]; __x[__b] = __x[__b].rotate_left(", rot[1], ");")
	}
	line("};")
	line("for __i in 0..4 {")
	line("    let mut __x = [0u32; 16];")
	line("    for __r in 0..16 {")
	line("        __x[__r] = __w[__r * 4 + __i];")
	line("    }")
	line("    // Four double rounds are ChaCha8's eight rounds.")
	line("    for _ in 0..4 {")
	line("        __qr(&mut __x, 0, 4, 8, 12); __qr(&mut __x, 1, 5, 9, 13); __qr(&mut __x, 2, 6, 10, 14); __qr(&mut __x, 3, 7, 11, 15);")
	line("        __qr(&mut __x, 0, 5, 10, 15); __qr(&mut __x, 1, 6, 11, 12); __qr(&mut __x, 2, 7, 8, 13); __qr(&mut __x, 3, 4, 9, 14);")
	line("    }")
	line("    // The key rows are added back; the others carry no entropy.")
	line("    for __r in 0..16 {")
	line("        __w[__r * 4 + __i] = if (4..12).contains(&__r) { __w[__r * 4 + __i].wrapping_add(__x[__r]) } else { __x[__r] };")
	line("    }")
	line("}")
	line("let mut __buf = [0u64; 32];")
	line("for __k in 0..32 {")
	line("    __buf[__k] = (__w[2 * __k] as u64) | ((__w[2 * __k + 1] as u64) << 32);")
	line("}")
	line("*", blocks, borrowMut.String(), " = Some(__buf);")
}
