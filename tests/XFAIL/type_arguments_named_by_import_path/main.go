package main

import (
	"errors"
	"fmt"
	"html/template"
	"iter"
	"math/rand/v2"
	"reflect"
	"strings"
	"sync/atomic"
	"unique"
	"unsafe"

	"example.com/x/dot.v2"
	"example.com/x/q"
)

type box[T any] struct{ v T }
type pair[K comparable, V any] struct {
	k K
	v V
}
type list[T any] []T
type chain[T any] map[string]T
type fn[T any] func(T) T
type Num int
type Int = int
type bytes = []byte
type M interface{ Do(template.HTML) }
type C[T any] interface{ Do(T) T }

func (box[T]) Get() (t T)  { return }
func (l list[T]) Do(t T) T { return t }

func show[T any]() {
	t := reflect.TypeFor[T]()
	fmt.Println(t, "|", t.Name(), "|", t.PkgPath())
}

func try(f func()) {
	defer func() { fmt.Println(recover()) }()
	f()
}

func locals[T any]() {
	type own struct{ t T }
	type gen[U any] struct {
		t T
		u U
	}
	show[own]()
	show[box[own]]()
	show[gen[string]]()
	show[box[gen[template.HTML]]]()
}

func main() {
	fmt.Printf("%T %T %T\n", early, box[int]{}.Local(), box[template.HTML]{}.Local())
	odd()
	f, _ := reflect.TypeFor[tagged]().FieldByName("A")
	fmt.Printf("%q %q\n", f.Tag, f.Tag.Get("k"))
	show[chan (<-chan template.HTML)]()
	try(func() {
		var x any = 1
		_ = x.(interface {
			Send(chan (<-chan template.HTML))
		})
	})
	show[box[template.HTML]]()
	show[atomic.Pointer[template.HTML]]()
	show[*atomic.Pointer[template.HTML]]()
	show[unique.Handle[template.HTML]]()
	show[box[box[template.HTML]]]()
	show[box[atomic.Pointer[template.HTML]]]()
	show[pair[rand.PCG, *rand.Rand]]()
	show[pair[string, any]]()
	show[box[error]]()
	show[box[[]byte]]()
	show[box[rune]]()
	show[box[bytes]]()
	show[box[unsafe.Pointer]]()
	show[box[uintptr]]()
	show[box[[3]template.HTML]]()
	show[box[map[template.HTML][]template.JS]]()
	show[box[func(template.HTML, ...template.JS)]]()
	show[box[func(int, string) (template.HTML, error)]]()
	show[box[func() template.HTML]]()
	show[box[func(func(template.HTML) bool)]]()
	show[box[iter.Seq[template.HTML]]]()
	show[box[iter.Seq2[template.HTML, int]]]()
	show[box[chan template.HTML]]()
	show[box[<-chan template.HTML]]()
	show[box[chan<- template.HTML]]()
	show[box[chan (<-chan template.HTML)]]()
	show[box[struct{}]]()
	show[box[interface{}]]()
	show[box[struct {
		a template.HTML
		B int `json:"b"`
		_ int
		c struct{ d int }
	}]]()
	show[box[struct {
		template.HTML
		*strings.Builder
		Num
	}]]()
	show[box[struct{ Int }]]()
	show[box[struct{ int }]]()
	show[box[struct{ error }]]()
	show[box[struct{ box[int] }]]()
	show[box[struct{ *box[template.HTML] }]]()
	show[box[struct{ q.Alias }]]()
	show[q.Emb]()
	show[box[M]]()
	show[box[C[template.HTML]]]()
	show[box[interface {
		Zed()
		do(template.HTML) error
		Abe(int) int
	}]]()
	show[box[q.I]]()
	show[box[interface{ q.I }]]()
	show[box[dot.D]]()
	show[dot.D]()
	show[dot.G[dot.D]]()
	show[box[dot.G[*dot.D]]]()
	show[list[template.HTML]]()
	show[fn[template.HTML]]()
	show[struct{ a box[template.HTML] }]()
	show[map[template.HTML]box[template.HTML]]()
	show[box[reflect.Value]]()
	show[box[Num]]()
	type _ func()
	type local int
	type _ struct{ v local }
	type gen[T any] struct{ v T }
	show[local]()
	show[box[local]]()
	show[gen[local]]()
	show[box[*gen[template.HTML]]]()
	show[box[struct{ local }]]()
	{
		type local string
		show[box[local]]()
	}
	func() {
		type local bool
		show[box[local]]()
	}()
	locals[int]()
	locals[template.HTML]()
	locals[local]()
	for _, x := range append(q.Boxed(), q.Hidden()) {
		fmt.Printf("%T\n", x)
	}
	var a any = box[template.HTML]{}
	try(func() { _ = a.(box[string]) })
	try(func() { _ = a.(M) })
	try(func() { _ = a.(C[template.HTML]) })
	var m any = map[any]int{}
	try(func() { m.(map[any]int)[box[[]template.HTML]{}] = 1 })
	fmt.Println(reflect.TypeFor[box[template.HTML]]().Method(0).Type, errors.ErrUnsupported != nil)
	fmt.Printf("%#v\n", box[template.HTML]{"x"})
}

func after() {
	type local uint
	show[box[local]]()
}
