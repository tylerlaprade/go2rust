package main

import (
	"bytes"
	"compress/flate"
	"compress/gzip"
	"fmt"
	"io"
	"strings"
	"sync"
)

type result struct {
	index int
	name  string
	ok    bool
	err   error
}

func compress(index int, text string, level int) []byte {
	var buf bytes.Buffer
	zw, err := gzip.NewWriterLevel(&buf, level)
	if err != nil {
		panic(err)
	}
	zw.Name = fmt.Sprintf("part-%d", index)
	zw.Write([]byte(text))
	zw.Close()
	return buf.Bytes()
}

func decompressAndCheck(index int, data []byte, text string) result {
	zr, err := gzip.NewReader(bytes.NewReader(data))
	if err != nil {
		return result{index: index, err: err}
	}
	out, err := io.ReadAll(zr)
	return result{index: index, name: zr.Name, ok: string(out) == text, err: err}
}

func main() {
	texts := []string{
		strings.Repeat("abc", 200),
		strings.Repeat("hello, gopher! ", 50),
		"short",
		"",
	}
	levels := []int{flate.BestSpeed, flate.DefaultCompression, flate.BestCompression, flate.HuffmanOnly}
	compressed := make([][]byte, len(texts))
	for i, text := range texts {
		compressed[i] = compress(i, text, levels[i])
		fmt.Printf("part %d: %d bytes compressed\n", i, len(compressed[i]))
	}

	results := make([]result, len(texts))
	var wg sync.WaitGroup
	ch := make(chan result)
	for i, text := range texts {
		wg.Add(1)
		go func(i int, text string) {
			defer wg.Done()
			ch <- decompressAndCheck(i, compressed[i], text)
		}(i, text)
	}
	go func() {
		wg.Wait()
		close(ch)
	}()
	for r := range ch {
		results[r.index] = r
	}
	for _, r := range results {
		fmt.Printf("part %d: name=%s ok=%v err=%v\n", r.index, r.name, r.ok, r.err)
	}

	pr, pw := io.Pipe()
	done := make(chan string)
	go func() {
		zr, err := gzip.NewReader(pr)
		if err != nil {
			done <- "pipe reader: " + err.Error()
			return
		}
		data, err := io.ReadAll(zr)
		done <- fmt.Sprintf("%sstream err: %v", data, err)
	}()
	zw := gzip.NewWriter(pw)
	for i := 0; i < 5; i++ {
		fmt.Fprintf(zw, "line %d of the streamed file\n", i)
	}
	zw.Close()
	pw.Close()
	fmt.Println(<-done)
}
