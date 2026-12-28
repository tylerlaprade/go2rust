package main

import (
	"bytes"
	"io"
	"sync"
)

type inner struct{ n int }

func (i inner) get() int   { return i.n }
func (i *inner) set(n int) { i.n = n }

type reader interface{ get() int }

type wider interface {
	reader
	set(int)
}

type holds struct{ reader }

type deep struct{ *holds }

type both[T any] struct{ a, b T }

func (p *both[T]) left() T { return p.a }

type two struct{ both[string] }

type row[T any] struct{ *both[T] }

type locked struct {
	sync.Mutex
	bytes.Buffer
}

type alias = inner

func embeddedIn[T reader](v T) {
	name("T.get", T.get)
	name("v.get", v.get)
	name("both[T].left", (*both[T]).left)
}

func embedded() {
	i := inner{1}
	h := holds{i}
	d := deep{&h}
	var w wider = &i
	var r io.Reader = &bytes.Buffer{}
	var e error = io.EOF
	name("holds.get", holds.get)
	name("(*holds).get", (*holds).get)
	name("deep.get", deep.get)
	name("h.get", h.get)
	name("d.get", d.get)
	name("wider.get", wider.get)
	name("w.get", w.get)
	name("w.set", w.set)
	name("io.Reader.Read", io.Reader.Read)
	name("r.Read", r.Read)
	name("error.Error", error.Error)
	name("e.Error", e.Error)
	name("two.left", (*two).left)
	name("t.left", new(two).left)
	name("row.left", row[int].left)
	name("l.left", row[int]{&both[int]{}}.left)
	name("(*both).left", (*both[int]).left)
	name("locked.Lock", (*locked).Lock)
	name("l.Lock", new(locked).Lock)
	name("alias.get", alias.get)
	type local struct{ inner }
	name("local.get", local.get)
	name("(*local).set", (*local).set)
	name("struct.get", struct{ inner }.get)
	name("(*struct).set", (*struct{ inner }).set)
	name("interface.get", interface{ get() int }.get)
	var u interface{ get() int } = i
	name("u.get", u.get)
	embeddedIn(i)
	func() {
		type local struct{ reader }
		name("second local.get", local.get)
	}()
}
