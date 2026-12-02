package main

import "fmt"

// A function that returns an interface and returns a pointer, alone or among
// several results of another call, returns the pointer itself as the
// interface's value: a nil pointer stays a non-nil interface holding nil,
// and the value asserts back to the pointer type.

type Buffer int

func (b *Buffer) Read() int {
	if b == nil {
		return -1
	}
	return int(*b)
}

type Reader interface{ Read() int }

func make3() *Buffer {
	b := Buffer(3)
	return &b
}

func none() *Buffer { return nil }

func viaReturn() Reader     { return make3() }
func nilViaReturn() Reader  { return none() }
func pair() (*Buffer, bool) { return make3(), true }
func nilPair() (*Buffer, bool) {
	return nil, false
}
func viaPair() (Reader, bool)    { return pair() }
func nilViaPair() (Reader, bool) { return nilPair() }

func main() {
	r := viaReturn()
	b, ok := r.(*Buffer)
	*b = 4
	fmt.Println(ok, r.Read())

	r = nilViaReturn()
	b, ok = r.(*Buffer)
	fmt.Println(r != nil, b == nil, ok, r.Read())

	r, flag := viaPair()
	_, ok = r.(*Buffer)
	fmt.Println(ok, flag, r.Read())

	r, flag = nilViaPair()
	b, ok = r.(*Buffer)
	fmt.Println(r != nil, b == nil, ok, flag, r.Read())
}
