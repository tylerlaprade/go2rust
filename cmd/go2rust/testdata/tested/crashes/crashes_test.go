package crashes

import "testing"

func TestAt(t *testing.T) {
	t.Log("before")
	defer func() { t.Log("deferred") }()
	At([]int{1}, 1)
}

func TestNever(t *testing.T) {}
