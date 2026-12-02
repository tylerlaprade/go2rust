package main

import "fmt"

// string of a nil []byte or []rune is "", and so is string of a nil slice of
// a type defined on byte or rune. string of a slice of such a type is the
// text of its bytes or code points.

type MyByte byte
type MyRune rune
type Bytes []byte
type Runes []rune

func main() {
	var b []byte
	var r []rune
	var y []MyByte
	var z []MyRune
	var bs Bytes
	var rs Runes
	fmt.Printf("%q %q %q %q %q %q\n", string(b), string(r), string(y), string(z), string(bs), string(rs))

	y = []MyByte{104, 105}
	z = []MyRune{'h', 'é', -1}
	rs = Runes{'ü'}
	fmt.Println(string(y), string(z), len(string(z)), string(rs))
}
