package main

import (
	"container/list"
	"container/ring"
	"encoding/base64"
	"encoding/binary"
	"encoding/hex"
	"flag"
	"fmt"
	"hash/adler32"
	"hash/crc32"
	"hash/fnv"
	"math/cmplx"
	"math/rand"
	"path"
	"path/filepath"
	"unicode/utf16"
)

func main() {
	l := list.New()
	for i := 1; i <= 3; i++ {
		l.PushBack(i * i)
	}
	l.PushFront(0)
	for e := l.Front(); e != nil; e = e.Next() {
		fmt.Print(e.Value, " ")
	}
	fmt.Println(l.Len())

	r := ring.New(4)
	for i := 0; i < r.Len(); i++ {
		r.Value = i
		r = r.Next()
	}
	sum := 0
	r.Do(func(v any) { sum += v.(int) })
	fmt.Println(sum)

	data := []byte("go2rust")
	enc := base64.StdEncoding.EncodeToString(data)
	dec, err := base64.StdEncoding.DecodeString(enc)
	fmt.Println(enc, string(dec), err, hex.EncodeToString(data[:3]))
	buf := make([]byte, 8)
	binary.LittleEndian.PutUint32(buf, 0xdeadbeef)
	binary.BigEndian.PutUint16(buf[4:], 0x1234)
	fmt.Println(hex.EncodeToString(buf), binary.LittleEndian.Uint32(buf))

	h := fnv.New32a()
	h.Write(data)
	fmt.Println(h.Sum32(), crc32.ChecksumIEEE(data), adler32.Checksum(data))

	fs := flag.NewFlagSet("tool", flag.ContinueOnError)
	n := fs.Int("n", 3, "count")
	name := fs.String("name", "x", "name")
	verbose := fs.Bool("v", false, "verbose")
	err = fs.Parse([]string{"-n", "7", "-v", "--name=rust", "rest", "args"})
	fmt.Println(*n, *name, *verbose, fs.Args(), err)

	c := cmplx.Sqrt(-4)
	fmt.Println(c, cmplx.Abs(3+4i))

	rng := rand.New(rand.NewSource(42))
	fmt.Println(rng.Intn(100), rng.Intn(100), rng.Float64() < 1)

	fmt.Println(path.Join("a", "b/../c", "d"), path.Ext("x.tar.gz"), filepath.Base("/tmp/dir/file.txt"), filepath.Dir("a/b/c"))
	units := utf16.Encode([]rune("héllo😀"))
	fmt.Println(len(units), string(utf16.Decode(units)))
}
