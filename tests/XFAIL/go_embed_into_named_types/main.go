package main

import (
	"embed"
	"fmt"
)

type table string

func (t table) at(i int) byte { return t[i] }

type raw []byte

func (r raw) sum() (n int) {
	for _, b := range r {
		n += int(b)
	}
	return n
}

type octet byte

func (o octet) double() int { return int(o) * 2 }

type octets []octet

type text = string

type tree = embed.FS

//go:embed data.bin
var named table

//go:embed data.bin
var bytes raw

//go:embed data.bin
var plain []octet

//go:embed data.bin
var both octets

//go:embed data.bin
var alias text

//go:embed data.bin
var files tree

func main() {
	fmt.Printf("%T %q %d\n", named, named, named.at(4))
	bytes[0] = 'O'
	fmt.Printf("%T %q %d\n", bytes, bytes, bytes.sum())
	fmt.Printf("%T %v %d\n", plain, plain, plain[5].double())
	fmt.Printf("%T %v %d\n", both, len(both), both[5].double())
	fmt.Printf("%T %q\n", alias, alias)
	b, err := files.ReadFile("data.bin")
	fmt.Printf("%q %v\n", b, err)
}
