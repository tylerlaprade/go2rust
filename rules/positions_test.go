package rules

import (
	"go/token"
	"testing"
)

func TestCallStartingWithItsCalleeSharesItsPosition(t *testing.T) {
	for _, c := range []struct{ callee, want string }{
		{"f", "f"},
		{placed(5, "get!(b.f)"), "/*\x01<5,9*/get!(b.f)/*\x01>*/"},
		{"(" + placed(5, "get!(b.f)") + ".0)", "(/*\x01<5,9*/get!(b.f)/*\x01>*/.0)"},
		{placed(5, placed(6, "g()")+".get()()"), "/*\x01<5,9*//*\x01<6,9*/g()/*\x01>*/.get()()/*\x01>*/"},
		{"g(" + placed(5, "get!(b.f)") + ")", "g(" + placed(5, "get!(b.f)") + ")"},
	} {
		if got := startingAlso(token.Pos(9), c.callee); got != c.want {
			t.Errorf("%q: got %q, want %q", c.callee, got, c.want)
		}
	}
}
