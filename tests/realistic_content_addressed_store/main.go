// A realistic program: a content-addressed blob store. Blobs are keyed by
// the hex SHA-256 of their bytes, so storing the same bytes twice keeps one
// copy; a manifest names files by their blob keys; hooks run on each new
// blob; verification rehashes every blob and reports corruption.
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"hash"
	"sort"
	"strings"
)

type Key string

func keyOf(data []byte) Key {
	sum := sha256.Sum256(data)
	return Key(hex.EncodeToString(sum[:]))
}

func (k Key) Short() string { return string(k[:12]) }

type Hook func(k Key, size int) string

type Store struct {
	blobs map[Key][]byte
	refs  map[Key]int
	hooks []Hook
	log   []string
}

func NewStore() *Store {
	return &Store{blobs: map[Key][]byte{}, refs: map[Key]int{}, hooks: make([]Hook, 2)}
}

func (s *Store) Put(data []byte) Key {
	k := keyOf(data)
	if _, ok := s.blobs[k]; !ok {
		s.blobs[k] = append([]byte(nil), data...)
		for _, h := range s.hooks {
			if h != nil {
				s.log = append(s.log, h(k, len(data)))
			}
		}
	}
	s.refs[k]++
	return k
}

var ErrMissing = errors.New("blob missing")

func (s *Store) Get(k Key) ([]byte, error) {
	data, ok := s.blobs[k]
	if !ok {
		return nil, fmt.Errorf("get %s: %w", k.Short(), ErrMissing)
	}
	return data, nil
}

func (s *Store) Verify() []Key {
	var bad []Key
	for k, data := range s.blobs {
		if keyOf(data) != k {
			bad = append(bad, k)
		}
	}
	sort.Slice(bad, func(i, j int) bool { return bad[i] < bad[j] })
	return bad
}

type Manifest struct {
	files map[string]Key
}

func (m *Manifest) Add(s *Store, name, content string) {
	m.files[name] = s.Put([]byte(content))
}

func (m *Manifest) Digest(h hash.Hash) string {
	names := make([]string, 0, len(m.files))
	for name := range m.files {
		names = append(names, name)
	}
	sort.Strings(names)
	for _, name := range names {
		fmt.Fprintf(h, "%s=%s\n", name, m.files[name])
	}
	return hex.EncodeToString(h.Sum(nil))[:16]
}

func main() {
	s := NewStore()
	s.hooks[0] = func(k Key, size int) string { return fmt.Sprintf("new %s (%d bytes)", k.Short(), size) }
	counter := 0
	s.hooks[1] = func(k Key, size int) string { counter++; return fmt.Sprint("blob #", counter) }

	m := &Manifest{files: map[string]Key{}}
	m.Add(s, "README", "hello world\n")
	m.Add(s, "LICENSE", "MIT\n")
	m.Add(s, "copy-of-README", "hello world\n")
	m.Add(s, "notes.txt", strings.Repeat("note ", 20))

	for _, line := range s.log {
		fmt.Println(line)
	}
	fmt.Println("blobs:", len(s.blobs), "refs of README:", s.refs[m.files["README"]])
	fmt.Println("manifest:", m.Digest(sha256.New()))
	fmt.Println("manifest/224:", m.Digest(sha256.New224()))

	data, err := s.Get(m.files["LICENSE"])
	fmt.Printf("%q %v\n", data, err)
	_, err = s.Get(keyOf([]byte("nope")))
	fmt.Println(err, errors.Is(err, ErrMissing))

	fmt.Println("bad before:", len(s.Verify()))
	s.blobs[m.files["LICENSE"]][0] = 'X'
	for _, k := range s.Verify() {
		fmt.Println("corrupt:", k.Short())
	}
}
