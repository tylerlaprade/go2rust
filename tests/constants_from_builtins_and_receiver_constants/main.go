package main

import (
	"fmt"
	"unsafe"
)

const (
	magic       = "chk\x01"
	headerSize  = len(magic) + 4
	trailerSize = len("end") * 2
	wordSize    = unsafe.Sizeof(uint64(0))
	offset32    = 2166136261
	prime32     = 16777619
)

var table = [...]int{1, 2, 3, 4}

const tableLen = len(table)

type sum32 uint32

func (s *sum32) Reset() { *s = offset32 }

func (s *sum32) Write(data []byte) {
	h := *s
	for _, c := range data {
		h ^= sum32(c)
		h *= prime32
	}
	*s = h
}

type Level int8

const maxLevel = 3

func (l *Level) Raise() {
	if *l < maxLevel {
		*l++
		return
	}
	*l = maxLevel
}

func (l *Level) Clear() { *l = 0 }

func main() {
	fmt.Println(headerSize, trailerSize, wordSize, tableLen)
	buf := make([]byte, 0, headerSize)
	buf = append(buf, magic...)
	fmt.Println(len(buf), cap(buf) == headerSize)

	var s sum32
	s.Reset()
	s.Write([]byte("abc"))
	fmt.Println(uint32(s))
	s.Reset()
	fmt.Println(uint32(s) == offset32)

	var l Level
	for i := 0; i < 5; i++ {
		l.Raise()
	}
	fmt.Println(l)
	l.Clear()
	fmt.Println(l)
}
