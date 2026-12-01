package dep

import "fmt"

type Code int

func (c Code) Error() string { return fmt.Sprint("dep code ", int(c)) }

type Pair struct{ A, B int }

func (p Pair) Error() string { return fmt.Sprint("dep pair ", p.A, p.B) }

func Fail(n int) error {
	if n == 0 {
		return nil
	}
	return fmt.Errorf("fail: %w", Code(n))
}

func Both() error { return Pair{1, 2} }
