package main

import (
	"crypto/aes"
	"crypto/cipher"
	"crypto/subtle"
	"encoding/hex"
	"fmt"
	"unsafe"
)

// On amd64 Go reads and writes words at any address: a word slice or a
// word pointer over bytes at an odd offset, as crypto's XOR loops do.
func main() {
	b := make([]byte, 24)
	for i := range b {
		b[i] = byte(i)
	}
	words := unsafe.Slice((*uint64)(unsafe.Pointer(&b[3])), 2)
	fmt.Printf("%#x %#x\n", words[0], words[1])
	words[1] = 0x1122334455667788
	fmt.Println(b[11:19])

	p := (*uint32)(unsafe.Pointer(&b[1]))
	*p ^= 0xffffffff
	fmt.Printf("%#x %v\n", *p, b[:6])

	x, y := make([]byte, 40), make([]byte, 40)
	for i := range x {
		x[i], y[i] = byte(i*7), byte(i*13)
	}
	dst := make([]byte, 40)
	n := subtle.XORBytes(dst[1:], x[3:], y[5:])
	fmt.Println(n, dst[:12])

	block, _ := aes.NewCipher([]byte("0123456789abcdef"))
	gcm, _ := cipher.NewGCM(block)
	sealed := gcm.Seal(nil, []byte("nonce-12byte"), []byte("attack at dawn, unaligned"), []byte("ad"))
	fmt.Println(hex.EncodeToString(sealed))
	opened, err := gcm.Open(nil, []byte("nonce-12byte"), sealed, []byte("ad"))
	fmt.Println(string(opened), err)
}
