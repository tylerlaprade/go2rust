package main

import (
	"fmt"
	"hash"
	"hash/adler32"
	"hash/crc32"
	"io"
	"strings"
)

// Checksums from hash/crc32 and hash/adler32, translated from Go's source:
// the IEEE and Castagnoli tables, the streaming hashes and their Sum.

func sum(h hash.Hash32, parts ...string) uint32 {
	for _, p := range parts {
		io.WriteString(h, p)
	}
	return h.Sum32()
}

func main() {
	data := []byte("The quick brown fox jumps over the lazy dog")
	fmt.Printf("%08x\n", crc32.ChecksumIEEE(data))
	fmt.Printf("%08x\n", crc32.Checksum(data, crc32.MakeTable(crc32.Castagnoli)))
	fmt.Printf("%08x\n", crc32.Checksum(data, crc32.MakeTable(crc32.Koopman)))
	fmt.Printf("%08x\n", crc32.Update(crc32.ChecksumIEEE(data[:9]), crc32.IEEETable, data[9:]))

	h := crc32.NewIEEE()
	fmt.Printf("%08x %d %d\n", sum(h, "The quick ", "brown fox ", "jumps over the lazy dog"), h.Size(), h.BlockSize())
	fmt.Printf("%x\n", h.Sum([]byte("prefix:")))
	h.Reset()
	fmt.Printf("%08x\n", h.Sum32())

	fmt.Printf("%08x\n", adler32.Checksum(data))
	a := adler32.New()
	fmt.Printf("%08x\n", sum(a, strings.Repeat("abc", 2000)))
	a.Reset()
	fmt.Printf("%08x %d\n", sum(a, "Wikipedia"), a.Size())

	// A long input runs the slicing-by-8 path.
	long := []byte(strings.Repeat("go2rust ", 1000))
	fmt.Printf("%08x %08x\n", crc32.ChecksumIEEE(long), adler32.Checksum(long))
}
