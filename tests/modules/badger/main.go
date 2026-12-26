package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"time"

	"github.com/dgraph-io/badger/v4"
	"github.com/dgraph-io/badger/v4/options"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func use(o badger.Options) {
	db, err := badger.Open(o.WithLogger(nil))
	check(err)
	w := db.NewWriteBatch()
	for i := range 20000 {
		check(w.Set(fmt.Appendf(nil, "key%05d", i), bytes.Repeat(fmt.Appendf(nil, "%d,", i), 1+i%50)))
	}
	check(w.Flush())
	check(db.Update(func(tx *badger.Txn) error {
		check(tx.Set([]byte("one"), []byte("1")))
		check(tx.SetEntry(badger.NewEntry([]byte("gone"), []byte("x")).WithTTL(time.Nanosecond)))
		check(tx.SetEntry(badger.NewEntry([]byte("marked"), []byte("m")).WithMeta(7)))
		i, err := tx.Get([]byte("one"))
		check(err)
		return i.Value(func(v []byte) error { fmt.Printf("own write %s\n", v); return nil })
	}))
	fmt.Println(db.Update(func(tx *badger.Txn) error {
		tx.Delete([]byte("one"))
		return errors.New("rolled back")
	}))
	a, b := db.NewTransaction(true), db.NewTransaction(true)
	for _, tx := range []*badger.Txn{a, b} {
		_, err := tx.Get([]byte("one"))
		check(err)
		check(tx.Set([]byte("one"), []byte("2")))
	}
	fmt.Println(a.Commit(), b.Commit())
	check(db.View(func(tx *badger.Txn) error {
		_, err := tx.Get([]byte("none"))
		fmt.Println(err, err == badger.ErrKeyNotFound)
		_, err = tx.Get([]byte("gone"))
		fmt.Println(err)
		i, err := tx.Get([]byte("marked"))
		check(err)
		v, err := i.ValueCopy(nil)
		fmt.Println(string(v), i.UserMeta(), err)
		it := tx.NewIterator(badger.IteratorOptions{PrefetchValues: true, PrefetchSize: 10, Prefix: []byte("key0")})
		defer it.Close()
		n, size := 0, 0
		for it.Rewind(); it.Valid(); it.Next() {
			n++
			size += int(it.Item().ValueSize())
		}
		fmt.Println(n, size)
		o := badger.DefaultIteratorOptions
		o.Reverse = true
		back := tx.NewIterator(o)
		defer back.Close()
		back.Seek([]byte("key00500"))
		fmt.Println(string(back.Item().Key()))
		return nil
	}))
	check(db.DropPrefix([]byte("key0")))
	left := 0
	check(db.View(func(tx *badger.Txn) error {
		it := tx.NewIterator(badger.DefaultIteratorOptions)
		defer it.Close()
		for it.Rewind(); it.Valid(); it.Next() {
			left++
		}
		return nil
	}))
	fmt.Println("left", left)
	check(db.Close())
}

func main() {
	use(badger.DefaultOptions("").WithInMemory(true))
	dir, err := os.MkdirTemp("", "badger")
	check(err)
	defer os.RemoveAll(dir)
	use(badger.DefaultOptions(dir).WithCompression(options.ZSTD).WithEncryptionKey(bytes.Repeat([]byte("k"), 32)).WithIndexCacheSize(1 << 20).WithMemTableSize(1 << 20).WithValueThreshold(100))
	db, err := badger.Open(badger.DefaultOptions(dir).WithLogger(nil).WithEncryptionKey(bytes.Repeat([]byte("k"), 32)).WithIndexCacheSize(1 << 20))
	check(err)
	check(db.View(func(tx *badger.Txn) error {
		i, err := tx.Get([]byte("one"))
		check(err)
		return i.Value(func(v []byte) error { fmt.Printf("after reopening %s\n", v); return nil })
	}))
	var backup bytes.Buffer
	_, err = db.Backup(&backup, 0)
	fmt.Println(err, backup.Len() > 1000, db.Close())
	_, err = badger.Open(badger.DefaultOptions(dir).WithLogger(nil).WithEncryptionKey(bytes.Repeat([]byte("w"), 32)).WithIndexCacheSize(1 << 20))
	fmt.Println(err != nil)
}
