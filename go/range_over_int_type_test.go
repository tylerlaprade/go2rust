package main

import (
	"strings"
	"testing"
)

func TestRangeOverIntegerConstantIsInt(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	for i := range 3 {
		fmt.Println(any(i))
	}
}
`)
	if !strings.Contains(rust, "for i in 0..((3) as i64) {") || !strings.Contains(rust, "Box::new(i) as Box<dyn Any>") {
		t.Fatalf("i should be an i64 and box as one:\n%s", rust)
	}
}

func TestRangeOverLenIsInt(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	xs := []int{1, 2}
	for i := range len(xs) {
		fmt.Println(xs[i] * i)
	}
}
`)
	if !strings.Contains(rust, "__range_len }) as i64) {") {
		t.Fatalf("the range over len(xs) should be over i64:\n%s", rust)
	}
}

func TestRangeKeyShadowsCapturedNameInClosure(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func run(i int) {
	f := func() {
		fmt.Println(i)
		for i := range 1 {
			x := any(i)
			fmt.Println(x)
		}
	}
	f()
}

func main() { run(99) }
`)
	if !strings.Contains(rust, "Box::new(i) as Box<dyn Any>") {
		t.Fatalf("the range's i should be boxed, not the captured one:\n%s", rust)
	}
}
