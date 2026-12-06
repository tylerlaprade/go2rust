package main

import (
	"bytes"
	"compress/zlib"
	"encoding/base32"
	"encoding/pem"
	"fmt"
	"io"
	"strings"
	"sync"
)

// compress runs on main: a flate compressor is too big for a goroutine's
// stack in a debug build (#632).
func compress(text string) []byte {
	var buf bytes.Buffer
	zw := zlib.NewWriter(&buf)
	zw.Write([]byte(text))
	zw.Close()
	return buf.Bytes()
}

func check(text string, compressed []byte) string {
	zr, err := zlib.NewReader(bytes.NewReader(compressed))
	if err != nil {
		return err.Error()
	}
	out, err := io.ReadAll(zr)
	return fmt.Sprintf("%d bytes -> %d, same=%v err=%v", len(text), len(compressed), string(out) == text, err)
}

func main() {
	texts := []string{strings.Repeat("ab", 300), "hello zlib", ""}
	results := make(chan string, len(texts))
	var wg sync.WaitGroup
	for _, t := range texts {
		compressed := compress(t)
		wg.Add(1)
		go func(t string) {
			defer wg.Done()
			results <- check(t, compressed)
		}(t)
		wg.Wait()
		fmt.Println(<-results)
	}

	encoded := make(chan string)
	go func() {
		encoded <- base32.StdEncoding.EncodeToString([]byte("from a goroutine"))
	}()
	e := <-encoded
	d, err := base32.StdEncoding.DecodeString(e)
	fmt.Println(e, string(d), err)

	blocks := make(chan *pem.Block)
	go func() {
		b, _ := pem.Decode(pem.EncodeToMemory(&pem.Block{Type: "NOTE", Bytes: []byte("pem in a goroutine")}))
		blocks <- b
	}()
	b := <-blocks
	fmt.Println(b.Type, string(b.Bytes))
}
