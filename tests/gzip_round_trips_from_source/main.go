package main

import (
	"bytes"
	"compress/flate"
	"compress/gzip"
	"fmt"
	"io"
	"strings"
)

func gzipRoundTrip(text string) {
	var buf bytes.Buffer
	zw := gzip.NewWriter(&buf)
	zw.Name = "notes.txt"
	zw.Comment = "a comment"
	if _, err := zw.Write([]byte(text)); err != nil {
		fmt.Println("write:", err)
		return
	}
	if err := zw.Close(); err != nil {
		fmt.Println("close:", err)
		return
	}
	compressed := buf.Bytes()
	fmt.Printf("gzip: %d bytes in, %d bytes out, magic %x\n", len(text), len(compressed), compressed[:2])

	zr, err := gzip.NewReader(bytes.NewReader(compressed))
	if err != nil {
		fmt.Println("reader:", err)
		return
	}
	fmt.Printf("header: name=%q comment=%q\n", zr.Name, zr.Comment)
	out, err := io.ReadAll(zr)
	if err != nil {
		fmt.Println("read:", err)
		return
	}
	fmt.Println("same:", string(out) == text, "len:", len(out))
	if err := zr.Close(); err != nil {
		fmt.Println("reader close:", err)
	}
}

func flateLevels(text string) {
	for _, level := range []int{flate.NoCompression, flate.BestSpeed, flate.DefaultCompression, flate.BestCompression, flate.HuffmanOnly} {
		var buf bytes.Buffer
		fw, err := flate.NewWriter(&buf, level)
		if err != nil {
			fmt.Println("level", level, "error:", err)
			continue
		}
		fw.Write([]byte(text))
		fw.Close()
		n := buf.Len()
		fr := flate.NewReader(&buf)
		out, err := io.ReadAll(fr)
		fr.Close()
		fmt.Printf("level %d: %d bytes, round trip ok=%v err=%v\n", level, n, string(out) == text, err)
	}
	if _, err := flate.NewWriter(io.Discard, 42); err != nil {
		fmt.Println("bad level:", err)
	}
}

func corrupt() {
	_, err := gzip.NewReader(strings.NewReader("not gzip data at all"))
	fmt.Println("corrupt header:", err)

	var buf bytes.Buffer
	zw := gzip.NewWriter(&buf)
	zw.Write([]byte("some data that will be cut short before the trailer"))
	zw.Close()
	truncated := buf.Bytes()[:buf.Len()-6]
	zr, err := gzip.NewReader(bytes.NewReader(truncated))
	if err != nil {
		fmt.Println("truncated header:", err)
		return
	}
	_, err = io.ReadAll(zr)
	fmt.Println("truncated body:", err)
}

func main() {
	text := strings.Repeat("the quick brown fox jumps over the lazy dog. ", 40)
	gzipRoundTrip(text)
	gzipRoundTrip("")
	flateLevels(text)
	corrupt()
}
