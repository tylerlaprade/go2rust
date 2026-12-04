package main

import (
	"bytes"
	"encoding/base64"
	"encoding/binary"
	"fmt"
	"path"
)

type record struct {
	id    uint32
	score uint16
	name  string
}

// encode writes a record as a length-prefixed binary frame.
func encode(r record) []byte {
	buf := make([]byte, 6, 16)
	binary.BigEndian.PutUint32(buf, r.id)
	binary.LittleEndian.PutUint16(buf[4:], r.score)
	buf = binary.AppendUvarint(buf, uint64(len(r.name)))
	return append(buf, r.name...)
}

func decode(b []byte) record {
	n, size := binary.Uvarint(b[6:])
	start := 6 + size
	return record{
		id:    binary.BigEndian.Uint32(b),
		score: binary.LittleEndian.Uint16(b[4:]),
		name:  string(b[start : start+int(n)]),
	}
}

func main() {
	frame := encode(record{id: 0xdeadbeef, score: 512, name: "gopher"})
	fmt.Println(frame)
	token := base64.StdEncoding.EncodeToString(frame)
	fmt.Println(token, base64.URLEncoding.EncodeToString(frame), base64.RawStdEncoding.EncodeToString([]byte("a")))
	back, err := base64.StdEncoding.DecodeString(token)
	fmt.Println(decode(back), err)
	_, err = base64.StdEncoding.DecodeString("not base64!")
	fmt.Println(err)
	fmt.Println(base64.StdEncoding.EncodedLen(10), base64.RawURLEncoding.DecodedLen(14))

	var w bytes.Buffer
	binary.Write(&w, binary.BigEndian, uint16(258))
	binary.Write(&w, binary.LittleEndian, int32(-2))
	fmt.Println(w.Bytes())
	vb := binary.AppendVarint(nil, -300)
	v, n := binary.Varint(vb)
	fmt.Println(vb, v, n, binary.PutUvarint(make([]byte, binary.MaxVarintLen64), 1<<20))

	fmt.Println(path.Join("a", "b/../c", "/d"), path.Base("/x/y.txt"), path.Dir("/x/y.txt"), path.Ext("archive.tar.gz"))
	fmt.Println(path.Clean("/../a//b/./c/"), path.IsAbs("/a"), path.IsAbs("a"))
	dir, file := path.Split("static/css/site.css")
	fmt.Println(dir, file)
	matched, err := path.Match("*.go", "main.go")
	fmt.Println(matched, err)
	_, err = path.Match("[", "x")
	fmt.Println(err)
}
