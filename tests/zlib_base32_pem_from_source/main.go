package main

import (
	"bytes"
	"compress/zlib"
	"encoding/base32"
	"encoding/pem"
	"fmt"
	"io"
	"strings"
)

func zlibRoundTrip() {
	text := strings.Repeat("zlib wraps deflate with an adler-32 checksum. ", 20)
	var buf bytes.Buffer
	zw, err := zlib.NewWriterLevel(&buf, zlib.BestCompression)
	if err != nil {
		fmt.Println("writer:", err)
		return
	}
	zw.Write([]byte(text))
	zw.Close()
	fmt.Printf("zlib: %d -> %d bytes, header %x, trailer %x\n", len(text), buf.Len(), buf.Bytes()[:2], buf.Bytes()[buf.Len()-4:])
	zr, err := zlib.NewReader(bytes.NewReader(buf.Bytes()))
	if err != nil {
		fmt.Println("reader:", err)
		return
	}
	out, err := io.ReadAll(zr)
	fmt.Println("zlib same:", string(out) == text, err)
	zr.Close()

	bad := append([]byte(nil), buf.Bytes()...)
	bad[len(bad)-1] ^= 0xff
	zr, _ = zlib.NewReader(bytes.NewReader(bad))
	_, err = io.ReadAll(zr)
	fmt.Println("bad checksum:", err)
	_, err = zlib.NewReader(strings.NewReader("xx"))
	fmt.Println("bad header:", err)
}

func base32s() {
	msg := []byte("base32 of some bytes!")
	std := base32.StdEncoding.EncodeToString(msg)
	hex := base32.HexEncoding.EncodeToString(msg)
	raw := base32.StdEncoding.WithPadding(base32.NoPadding).EncodeToString(msg)
	fmt.Println(std)
	fmt.Println(hex)
	fmt.Println(raw)
	back, err := base32.StdEncoding.DecodeString(std)
	fmt.Println(string(back), err)
	_, err = base32.StdEncoding.DecodeString("NOT*VALID")
	fmt.Println("decode error:", err)
	custom := base32.NewEncoding("ybndrfg8ejkmcpqxot1uwisza345h769").WithPadding(base32.NoPadding)
	fmt.Println(custom.EncodeToString([]byte("zbase32")))
}

func pems() {
	block := &pem.Block{
		Type:    "TEST DATA",
		Headers: map[string]string{"Proc-Type": "4,ENCRYPTED", "Comment": "made in a test"},
		Bytes:   bytes.Repeat([]byte{0, 1, 2, 3, 250, 251, 252, 253}, 10),
	}
	encoded := pem.EncodeToMemory(block)
	fmt.Print(string(encoded))
	input := append([]byte("leading text\n"), encoded...)
	input = append(input, []byte("trailing text\n")...)
	decoded, rest := pem.Decode(input)
	fmt.Println(decoded.Type, len(decoded.Bytes), bytes.Equal(decoded.Bytes, block.Bytes), decoded.Headers["Comment"], string(rest))
	none, rest := pem.Decode([]byte("no pem here"))
	fmt.Println(none == nil, string(rest))
}

func main() {
	zlibRoundTrip()
	base32s()
	pems()
}
