package store

import "fmt"

// DB is a store whose methods all take a pointer.
type DB struct {
	name string
	data map[string]string
	hits int
}

func Open(name string) *DB {
	return &DB{name: name, data: map[string]string{}}
}

func (d *DB) Put(key, value string) {
	d.data[key] = value
}

func (d *DB) Get(key string) (string, bool) {
	d.hits++
	v, ok := d.data[key]
	return v, ok
}

func (d *DB) Name() string {
	return d.name
}

func (d *DB) Hits() int {
	return d.hits
}

func (d *DB) String() string {
	return fmt.Sprintf("DB(%s, %d keys)", d.name, len(d.data))
}
