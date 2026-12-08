package main

import (
	"strings"
	"testing"
)

// The shapes of hash/crc32 and hash/adler32 from source: a store through a
// pointer to a defined array goes into the array's own cell, &t[0] of a
// table of tables points into the inner array's cell, a range over a
// pointer to a [256]uint32 table builds its zero array element by element, and
// *d = update(*d, p) for a defined scalar takes the call's result out of its
// cell (defined_array_pointer_elements).
func TestDefinedArrayPointerShapesOfHashPackages(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

// The shapes of hash/crc32 and hash/adler32 in a program: a defined
// [256]uint32 table filled through a pointer to it, a table of tables whose
// first element is passed by address, a range over a pointer to a table,
// and a defined scalar whose pointer method stores a function's result.

type Table [256]uint32

type slicing8Table [8]Table

func populate(poly uint32, t *Table) {
	for i := 0; i < 256; i++ {
		crc := uint32(i)
		for j := 0; j < 8; j++ {
			if crc&1 == 1 {
				crc = (crc >> 1) ^ poly
			} else {
				crc >>= 1
			}
		}
		t[i] = crc
	}
}

func makeSlicing(poly uint32) *slicing8Table {
	t := new(slicing8Table)
	populate(poly, &t[0])
	for i := 0; i < 256; i++ {
		crc := t[0][i]
		for j := 1; j < 8; j++ {
			crc = t[0][crc&0xFF] ^ (crc >> 8)
			t[j][i] = crc
		}
	}
	return t
}

func tableSum(t *Table) uint32 {
	var s uint32
	for _, x := range t {
		s += x
	}
	return s
}

type digest uint32

func update(d digest, p []byte) digest {
	s1, s2 := uint32(d&0xffff), uint32(d>>16)
	for _, b := range p {
		s1 = (s1 + uint32(b)) % 65521
		s2 = (s2 + s1) % 65521
	}
	return digest(s2<<16 | s1)
}

func (d *digest) Reset() { *d = 1 }

func (d *digest) Write(p []byte) (int, error) {
	*d = update(*d, p)
	return len(p), nil
}

func main() {
	var t Table
	populate(0xedb88320, &t)
	fmt.Printf("%08x %08x %08x\n", t[1], t[128], t[255])
	fmt.Printf("%08x\n", tableSum(&t))

	s := makeSlicing(0x82f63b78)
	fmt.Printf("%08x %08x %08x\n", s[0][1], s[3][200], s[7][255])

	d := new(digest)
	d.Reset()
	d.Write([]byte("Wiki"))
	d.Write([]byte("pedia"))
	fmt.Printf("%08x\n", uint32(*d))
}
`)
	for _, want := range []string{
		"let __seq_holder = { let __named_array = ",
		"__named_array }, (0) as usize)",
		// The loop reads the elements through t, as Go does.
		`unwrap_or_else(|| panic!("runtime error: invalid memory address or nil pointer dereference"))`,
		"let __call_result = update(",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "new_val.0.borrow_mut().take(); *self.0") && strings.Contains(rust, "p.clone()); let __new_value") {
		t.Fatalf("a call's result should be taken out of its cell before the store:\n%s", rust)
	}
}
