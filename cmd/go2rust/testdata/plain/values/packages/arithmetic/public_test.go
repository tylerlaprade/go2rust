package arithmetic_test

import (
	"example.org/p_packages/arithmetic"
	"testing"
)

func TestSquare(t *testing.T) {
	if arithmetic.Square(4) != 16 {
		t.Fatal("wrong square")
	}
}
