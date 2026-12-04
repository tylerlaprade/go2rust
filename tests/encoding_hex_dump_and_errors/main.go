package main

import (
	"encoding/hex"
	"errors"
	"fmt"
	"os"
)

type packet struct {
	id      uint16
	payload []byte
}

func (p packet) String() string {
	return fmt.Sprintf("packet %04x: %s", p.id, hex.EncodeToString(p.payload))
}

func main() {
	fmt.Println(hex.EncodeToString([]byte("Hello, Gopher!")))
	decoded, err := hex.DecodeString("48656c6c6f")
	fmt.Println(string(decoded), err)

	_, err = hex.DecodeString("48zz")
	fmt.Println(err)
	var invalid hex.InvalidByteError
	fmt.Println(errors.As(err, &invalid), byte(invalid))
	_, err = hex.DecodeString("abc")
	fmt.Println(err, errors.Is(err, hex.ErrLength))

	dst := make([]byte, hex.EncodedLen(3))
	n := hex.Encode(dst, []byte{0xde, 0xad, 0xbf})
	fmt.Println(n, string(dst), hex.DecodedLen(len(dst)))
	fmt.Println(hex.AppendEncode([]byte("0x"), []byte{1, 2, 255}))

	fmt.Print(hex.Dump([]byte("go2rust translates Go into Rust\x00\x01")))
	dumper := hex.Dumper(os.Stdout)
	dumper.Write([]byte("streamed "))
	dumper.Write([]byte("dump"))
	dumper.Close()

	fmt.Println(packet{id: 7, payload: []byte{0xca, 0xfe}})
	fmt.Printf("%#U %#U\n", 'z', '世')
}
