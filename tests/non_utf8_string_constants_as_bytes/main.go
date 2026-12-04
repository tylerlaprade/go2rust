package main

import "fmt"

// Constants that are not valid UTF-8, as binary headers and lookup tables
// often are.
const (
	magic  = "\x89PNG\r\n\x1a\n"
	header = "\xff\x00ab"
	table  = "\x00\x01\x02\x03\xfe\xff"
)

type Frame []byte

func checksum(b []byte) int {
	sum := 0
	for _, c := range b {
		sum += int(c)
	}
	return sum
}

func main() {
	var sig [8]byte
	n := copy(sig[:], magic)
	fmt.Println(n, sig, len(magic), magic[0], magic[1:4])

	buf := make([]byte, 2)
	copy(buf, header[2:])
	fmt.Println(string(buf), header[2:3], len(header[1:]))

	out := make([]byte, 0, 8)
	out = append(out, table...)
	fmt.Println(out, checksum(out), table[4], table[len(table)-1])

	dst := make([]byte, len(table))
	m := copy(dst[1:], table)
	fmt.Println(m, dst)

	raw := []byte(header)
	frame := Frame(magic)
	fmt.Println(raw, len(frame), frame[0], checksum(frame))
}
