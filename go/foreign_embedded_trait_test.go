package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// An interface that embeds a local interface embedding io.Writer gets
// io.Writer's impl for its box, the interfaces themselves get no impls as
// types, and return &b for an io.Writer boxes b's pointer wrapper (#644).
func TestInterfaceEmbeddingForeignTraitThroughLocalOne(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/foreign-embed", `package main

import (
	"fmt"
	"io"
)

type LevelWriter interface {
	io.Writer
	Level() int
}

type Sink interface {
	LevelWriter
	Flush() string
}

type mem struct{ n, level int }

func (m *mem) Write(p []byte) (int, error) { m.n += len(p); return len(p), nil }
func (m *mem) Level() int                  { return m.level }
func (m *mem) Flush() string               { return fmt.Sprint(m.n) }

type byteCount int

func (b *byteCount) Write(p []byte) (int, error) {
	*b += byteCount(len(p))
	return len(p), nil
}

func newW() io.Writer {
	var b byteCount
	return &b
}

func main() {
	var s Sink = &mem{level: 2}
	fmt.Fprint(s, "abc")
	var w io.Writer = s
	fmt.Fprint(w, "de")
	n := newW()
	fmt.Fprint(n, "xyz")
	fmt.Println(s.Flush(), s.Level(), *n.(*byteCount))
}
`)
	rust := mustReadFile(t, filepath.Join(dir, "main.rs"))
	for _, want := range []string{
		"impl io::r#mod::Writer for Box<dyn Sink",
		"impl io::r#mod::Writer for Box<dyn LevelWriter",
		"Box::new(byteCountPtr(",
		"downcast_ref::<byteCountPtr>()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
	for _, unwanted := range []string{"impl LevelWriter for LevelWriter", "impl Sink for Sink", "impl LevelWriter for mem {"} {
		if strings.Contains(rust, unwanted) {
			t.Fatalf("unexpected %q in:\n%s", unwanted, rust)
		}
	}
}

// heap.Interface embeds sort.Interface, translated from source, and both
// traits are named Interface: the box of a heap.Interface implements
// sort.Interface with an equality that names sort's trait, as the box's
// own trait has a __go_eq_interface too.
func TestForeignEmbeddedTraitEqualityNamesItsTrait(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/heap-embed", `package main

import (
	"container/heap"
	"fmt"
)

type IntHeap []int

func (h IntHeap) Len() int           { return len(h) }
func (h IntHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h IntHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *IntHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *IntHeap) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func main() {
	h := &IntHeap{3, 1}
	heap.Init(h)
	fmt.Println(heap.Pop(h))
}
`)
	heapRs := mustReadFile(t, filepath.Join(dir, "vendor", "container_heap", "mod.rs"))
	if !strings.Contains(heapRs, "sort::r#mod::Interface::__go_eq_interface(&(**self), other)") {
		t.Fatalf("the adapter's equality should name sort's trait:\n%s", heapRs)
	}
	if strings.Contains(heapRs, "(**self).__go_eq_interface(other)") {
		t.Fatalf("(**self).__go_eq_interface is ambiguous between heap's and sort's traits:\n%s", heapRs)
	}
}
