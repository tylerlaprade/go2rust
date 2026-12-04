package main

import (
	"fmt"
	"hash"
	"hash/fnv"
	"io"
	"unicode/utf16"
)

func shard(key string, n uint32) uint32 {
	h := fnv.New32a()
	h.Write([]byte(key))
	return h.Sum32() % n
}

func digest(h hash.Hash, parts ...string) []byte {
	for _, p := range parts {
		io.WriteString(h, p)
	}
	return h.Sum(nil)
}

func main() {
	for _, k := range []string{"alice", "bob", "carol", "dave"} {
		fmt.Print(k, "->", shard(k, 8), " ")
	}
	fmt.Println()
	h64 := fnv.New64a()
	fmt.Fprintf(h64, "%s:%d", "user", 42)
	fmt.Println(h64.Sum64(), h64.Size(), h64.BlockSize())
	h64.Reset()
	fmt.Println(h64.Sum64())
	fmt.Printf("%x\n", digest(fnv.New64(), "a", "b", "c"))
	fmt.Printf("%x\n", digest(fnv.New128a(), "hello"))
	var hs []hash.Hash32 = []hash.Hash32{fnv.New32(), fnv.New32a()}
	for _, h := range hs {
		h.Write([]byte("go2rust"))
		fmt.Print(h.Sum32(), " ")
	}
	fmt.Println()

	units := utf16.Encode([]rune("héllo, 世界 😀"))
	fmt.Println(len(units), units[len(units)-2:])
	fmt.Println(string(utf16.Decode(units)), utf16.IsSurrogate(rune(units[len(units)-1])))
	r1, r2 := utf16.EncodeRune('😀')
	fmt.Println(r1, r2, utf16.DecodeRune(r1, r2) == '😀', utf16.RuneLen('a'), utf16.AppendRune(nil, '世'))
}
