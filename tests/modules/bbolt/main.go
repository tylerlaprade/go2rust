package main

import (
	"encoding/binary"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"time"

	bolt "go.etcd.io/bbolt"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func key(n uint64) []byte { return binary.BigEndian.AppendUint64(nil, n) }

func main() {
	dir, err := os.MkdirTemp("", "bolt")
	check(err)
	defer os.RemoveAll(dir)
	path := filepath.Join(dir, "a.db")
	db, err := bolt.Open(path, 0o600, &bolt.Options{Timeout: time.Second})
	check(err)
	_, err = bolt.Open(path, 0o600, &bolt.Options{Timeout: 100 * time.Millisecond})
	fmt.Println(err)
	check(db.Update(func(tx *bolt.Tx) error {
		b, err := tx.CreateBucketIfNotExists([]byte("items"))
		check(err)
		for range 5000 {
			n, _ := b.NextSequence()
			check(b.Put(key(n), []byte(strings.Repeat(fmt.Sprint(n, " "), 5))))
		}
		in, err := b.CreateBucket([]byte("nested"))
		check(err)
		_, err = b.CreateBucket([]byte("nested"))
		fmt.Println(err)
		fmt.Println(b.Put(nil, nil), b.Put([]byte("nested"), nil), b.Get([]byte("nested")) == nil)
		return in.Put([]byte("deep"), []byte("value"))
	}))
	fmt.Println(db.Update(func(tx *bolt.Tx) error {
		tx.Bucket([]byte("items")).Put(key(1), []byte("lost"))
		return errors.New("rolled back")
	}))
	check(db.Batch(func(tx *bolt.Tx) error {
		b := tx.Bucket([]byte("items"))
		c := b.Cursor()
		deleted := 0
		for k, v := c.Seek(key(100)); k != nil && len(k) == 8 && binary.BigEndian.Uint64(k) < 4000; k, v = c.Next() {
			if v != nil && binary.BigEndian.Uint64(k)%2 == 0 {
				check(c.Delete())
				deleted++
			}
		}
		fmt.Println("deleted", deleted > 1000)
		return nil
	}))
	check(db.Close())
	db, err = bolt.Open(path, 0o600, &bolt.Options{ReadOnly: true})
	check(err)
	check(db.View(func(tx *bolt.Tx) error {
		b := tx.Bucket([]byte("items"))
		s := b.Stats()
		fmt.Println(s.KeyN, s.Depth, s.LeafPageN > 10, b.Sequence())
		fmt.Printf("%s|%s\n", b.Get(key(1)), b.Bucket([]byte("nested")).Get([]byte("deep")))
		c := b.Cursor()
		k, v := c.Last()
		fmt.Println(string(k), v == nil)
		k, v = c.Prev()
		fmt.Println(k, string(v))
		n := 0
		fmt.Println(b.ForEach(func(k, v []byte) error {
			n += len(v)
			return nil
		}), n)
		for err := range tx.Check() {
			fmt.Println("damage:", err)
		}
		return nil
	}))
	fmt.Println(db.Update(func(*bolt.Tx) error { return nil }))
	check(db.Close())
	fmt.Println(db.View(func(*bolt.Tx) error { return nil }))
	check(os.WriteFile(path, []byte("not a database at all"), 0o600))
	_, err = bolt.Open(path, 0o600, nil)
	fmt.Println(err != nil)
}
