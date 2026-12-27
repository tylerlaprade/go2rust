package main

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"math/big"

	"github.com/klauspost/compress/s2"
	"golang.org/x/sys/cpu"
)

func main() {
	text := bytes.Repeat([]byte("the same words again and again, "), 2000)
	packed := s2.Encode(nil, text)
	back, err := s2.Decode(nil, packed)
	fmt.Println(len(packed), sha256.Sum256(packed), bytes.Equal(back, text), err)
	product := big.NewInt(1)
	for n := int64(1); n < 400; n++ {
		product.Mul(product, big.NewInt(n))
	}
	fmt.Println(product)
	fmt.Println(cpu.CacheLineSize, cpu.IsBigEndian)
}
