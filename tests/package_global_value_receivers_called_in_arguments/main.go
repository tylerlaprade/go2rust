// A method with a value receiver called on another package's variable,
// binary.LittleEndian.PutUint64(b, binary.LittleEndian.Uint64(a)), with an
// argument that calls a method on the same variable.
package main

import (
	"encoding/binary"
	"fmt"
)

type Codec struct {
	Name  string
	Shift uint
}

func (c Codec) Encode(v uint32) uint32 { return v<<c.Shift | 1 }
func (c Codec) Decode(v uint32) uint32 { return v >> c.Shift }
func (c Codec) Label(s string) string  { return c.Name + ":" + s }

var Default = Codec{"default", 2}

func swap(a [8]byte) (x [8]byte) {
	binary.BigEndian.PutUint64(x[:], binary.LittleEndian.Uint64(a[:]))
	return
}

func main() {
	a := [8]byte{1, 2, 3, 4, 5, 6, 7, 8}
	var b [8]byte
	binary.LittleEndian.PutUint64(b[:], binary.LittleEndian.Uint64(a[:]))
	fmt.Println(b == a, swap(a))
	buf := make([]byte, 6)
	binary.BigEndian.PutUint32(buf, binary.BigEndian.Uint32([]byte{0, 0, 1, 2}))
	binary.LittleEndian.PutUint16(buf[4:], binary.LittleEndian.Uint16(buf[2:4])+1)
	fmt.Println(buf)
	fmt.Println(Default.Decode(Default.Encode(5)), Default.Label(Default.Label("x")))
}
