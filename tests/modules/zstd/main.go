package main

import (
	"bytes"
	"compress/gzip"
	"crypto/sha256"
	"errors"
	"fmt"
	"io"
	"math/rand"
	"strings"

	"github.com/klauspost/compress/flate"
	kgzip "github.com/klauspost/compress/gzip"
	"github.com/klauspost/compress/zstd"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func main() {
	r := rand.New(rand.NewSource(1))
	words := strings.Fields("the quick brown fox jumps over a lazy dog GET /index.html 200 error id=42")
	var b strings.Builder
	for b.Len() < 800000 {
		b.WriteString(words[r.Intn(len(words))])
		b.WriteByte(" \n"[r.Intn(8)/7])
	}
	text := []byte(b.String())
	noise := make([]byte, 100000)
	r.Read(noise)
	for name, data := range map[string][]byte{"text": text} {
		for _, level := range []zstd.EncoderLevel{zstd.SpeedFastest, zstd.SpeedDefault, zstd.SpeedBetterCompression, zstd.SpeedBestCompression} {
			e, err := zstd.NewWriter(nil, zstd.WithEncoderLevel(level))
			check(err)
			out := e.EncodeAll(data, nil)
			d, err := zstd.NewReader(nil)
			check(err)
			back, err := d.DecodeAll(out, nil)
			fmt.Printf("%s %v %d %x %v %v\n", name, level, len(out), sha256.Sum256(out), err, bytes.Equal(back, data))
			d.Close()
		}
	}
	var stream bytes.Buffer
	e, err := zstd.NewWriter(&stream, zstd.WithEncoderConcurrency(2), zstd.WithWindowSize(1<<20))
	check(err)
	for part := range bytes.SplitAfterSeq(text, []byte("\n")) {
		_, err := e.Write(part)
		check(err)
	}
	check(e.Close())
	e.Reset(&stream)
	e.Write(noise)
	check(e.Close())
	fmt.Printf("%d %x\n", stream.Len(), sha256.Sum256(stream.Bytes()))
	d, err := zstd.NewReader(bytes.NewReader(stream.Bytes()))
	check(err)
	back, err := io.ReadAll(d)
	fmt.Println(len(back), err, bytes.Equal(back, append(bytes.Clone(text), noise...)))
	dictionary, _ := zstd.NewWriter(nil, zstd.WithEncoderDictRaw(9, text[:5000]))
	small := dictionary.EncodeAll(text[2000:2400], nil)
	with, _ := zstd.NewReader(nil, zstd.WithDecoderDictRaw(9, text[:5000]))
	got, err := with.DecodeAll(small, nil)
	fmt.Println(len(small), bytes.Equal(got, text[2000:2400]), err)
	_, err = d.DecodeAll(small, nil)
	fmt.Println(err)
	var h zstd.Header
	fmt.Println(h.Decode(small), h.DictionaryID, h.HasFCS, h.FrameContentSize)
	_, err = d.DecodeAll([]byte("not zstd"), nil)
	fmt.Println(err, errors.Is(err, zstd.ErrMagicMismatch))
	_, err = d.DecodeAll(small[:20], nil)
	fmt.Println(err)
	for _, level := range []int{flate.HuffmanOnly, 1, 3, 5, 6, 7, 9} {
		var out bytes.Buffer
		w, err := kgzip.NewWriterLevel(&out, level)
		check(err)
		w.Write(text)
		check(w.Close())
		zr, err := gzip.NewReader(&out)
		check(err)
		n := out.Len()
		back, err := io.ReadAll(zr)
		fmt.Println("gzip", level, n > 0, err, bytes.Equal(back, text))
	}
}
