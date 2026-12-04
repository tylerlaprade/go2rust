package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// math/rand is translated from source by default, and runtime_rand, which
// it links to runtime.rand, reads a random seed from the system.
func TestMathRandFromSourceHasRuntimeRand(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/rand-source", `package main

import (
	"fmt"
	"math/rand"
)

func main() {
	r := rand.New(rand.NewSource(42))
	fmt.Println(r.Intn(100), rand.Intn(10) < 10)
}
`)
	randRS := mustReadFile(t, filepath.Join(dir, "vendor", "math_rand", "mod.rs"))
	for _, want := range []string{"pub fn runtime_rand() -> u64 {", "u64::from_le_bytes(__rand_bytes)"} {
		if !strings.Contains(randRS, want) {
			t.Fatalf("missing %q in math/rand", want)
		}
	}
	if strings.Contains(randRS, "Go function declaration has no body") {
		t.Fatalf("math/rand should have no bodyless function left")
	}
}
