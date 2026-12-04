package main

import (
	"bufio"
	"fmt"
	"io"
	"sort"
	"strings"
)

type LevelWriter interface {
	io.Writer
	Level() int
}

type Sink interface {
	LevelWriter
	Flush() string
}

type memSink struct {
	sb    strings.Builder
	level int
}

func (m *memSink) Write(p []byte) (int, error) { return m.sb.Write(p) }
func (m *memSink) Level() int                  { return m.level }
func (m *memSink) Flush() string {
	s := m.sb.String()
	m.sb.Reset()
	return s
}

func logTo(w LevelWriter, msg string) {
	fmt.Fprintf(w, "[%d] %s\n", w.Level(), msg)
}

type byteCount int

func (b *byteCount) Write(p []byte) (int, error) {
	*b += byteCount(len(p))
	return len(p), nil
}

func newCounter() io.Writer {
	var b byteCount
	return &b
}

type lineRec struct{ lines []string }

func (r *lineRec) Write(p []byte) (int, error) {
	r.lines = append(r.lines, strings.TrimRight(string(p), "\n"))
	return len(p), nil
}

func newRecorder() io.Writer {
	var r lineRec
	return &r
}

type Named interface {
	sort.Interface
	Name(i int) string
}

type people []string

func (p people) Len() int           { return len(p) }
func (p people) Less(i, j int) bool { return p[i] < p[j] }
func (p people) Swap(i, j int)      { p[i], p[j] = p[j], p[i] }
func (p people) Name(i int) string  { return p[i] }

type Roster interface {
	Named
	Title() string
}

type team []string

func (t team) Len() int           { return len(t) }
func (t team) Less(i, j int) bool { return t[i] < t[j] }
func (t team) Swap(i, j int)      { t[i], t[j] = t[j], t[i] }
func (t team) Name(i int) string  { return t[i] }
func (t team) Title() string      { return "team" }

func main() {
	var s Sink = &memSink{level: 2}
	logTo(s, "hello")
	io.WriteString(s, "raw\n")
	var w io.Writer = s
	fmt.Fprint(w, "end")
	fmt.Println(s.Flush())

	c := newCounter()
	fmt.Fprintf(c, "%d-%s", 12345, "abc")
	bw := bufio.NewWriter(c)
	bw.WriteString("buffered")
	bw.Flush()
	fmt.Println(*c.(*byteCount))

	rec := newRecorder()
	fmt.Fprintln(rec, "first")
	fmt.Fprintln(rec, "second")
	if lr, ok := rec.(*lineRec); ok {
		fmt.Println(len(lr.lines), lr.lines)
	}

	var r Roster = team{"cy", "al", "bo"}
	sort.Sort(r)
	fmt.Println(r.Title(), r.Len(), r.Name(0), r.Name(2))
}
