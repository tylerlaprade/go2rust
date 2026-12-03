package main

import (
	"errors"
	"fmt"
)

// fmt.Errorf, Sprintf and Printf read the fields of two pointers to one
// struct in one call.
type M struct{ rows, cols int }

func (m *M) Check(o *M) error {
	if m.cols != o.rows {
		return fmt.Errorf("mismatch %dx%d * %dx%d", m.rows, m.cols, o.rows, o.cols)
	}
	return nil
}

func (m *M) Describe(o *M) string {
	return fmt.Sprintf("%d %d %d %d", m.rows, m.cols, o.rows, o.cols)
}

func (m *M) Print(o *M) {
	fmt.Println(m.rows, m.cols, o.rows, o.cols)
	fmt.Printf("%d %d\n", m.cols, o.cols)
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	a := &M{2, 3}
	fmt.Println(a.Check(a), a.Describe(a))
	a.Print(a)
	err := errors.New(fmt.Sprint(a.rows, a.rows))
	fmt.Println(err)
}
