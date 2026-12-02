package main

import "fmt"

// string(i) of an integer is the UTF-8 of the code point i, whatever the
// integer type, and U+FFFD when i is not a valid code point.

func main() {
	i := 3
	s := "x" + string(rune(i+'0'))
	var big int64 = 0x10FFFF + 1
	neg := -1
	var r rune = 'é'
	var u uint16 = 0x263A
	var surrogate int32 = 0xD800
	var b byte = 'z'
	fmt.Println(s, string(rune(i+'A')), string(r), string(rune(u)), string(b))
	fmt.Println([]byte(string(rune(big))), []byte(string(rune(neg))), []byte(string(surrogate)))
	n := 66
	smile := 0x1F600
	fmt.Println(string(rune(n)), len(string(rune(smile))))
}
