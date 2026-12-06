// Package store keeps counts. It does not import api, whose Storer its
// types satisfy.
package store

type DB struct {
	rows map[string]int
}

func New() *DB { return &DB{rows: map[string]int{}} }

func (d *DB) Put(k string, v int) { d.rows[k] = v }

func (d *DB) Get(k string) (int, bool) {
	v, ok := d.rows[k]
	return v, ok
}

// Len reports how many keys the DB holds.
func (d *DB) Len() int { return len(d.rows) }

// Fixed answers every key with the key's length and forgets what it is
// given.
type Fixed struct{}

func (Fixed) Get(k string) (int, bool) { return len(k), true }
func (Fixed) Put(k string, v int)      {}
