package store

type storeError string

func (e storeError) Error() string {
	return "store: " + string(e)
}

const empty = storeError("empty")

type link struct {
	value int
	up    *link
}

type chain[T any] struct {
	value T
	up    *chain[T]
}

func Take(n int) (int, error) {
	if n == 1 {
		return 0, empty
	}
	return n * 10, nil
}

func Check(name string) error {
	if name == "" {
		return storeError("no name")
	}
	return nil
}
