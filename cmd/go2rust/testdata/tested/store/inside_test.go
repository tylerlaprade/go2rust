package store

import "testing"

var fixture = say("test var fixture")

func init() { say("init inside_test.go") }

func Secret(i *Item) int { return i.secret }

func TestSecret(t *testing.T) {
	if got := New(4).secret; got != 4 {
		t.Errorf("secret = %d", got)
	}
}

func TestSkips(t *testing.T) { t.Skip("skipped on purpose") }

func TestParts(t *testing.T) {
	for _, name := range []string{"one", "two"} {
		t.Run(name, func(t *testing.T) {})
	}
}

func BenchmarkNew(b *testing.B) {
	for b.Loop() {
		New(1)
	}
}

func FuzzNew(f *testing.F) {
	f.Add(1)
	f.Add(2)
	f.Fuzz(func(t *testing.T, n int) {
		if New(n).secret != n {
			t.Fail()
		}
	})
}
