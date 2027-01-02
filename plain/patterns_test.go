package plain

import (
	"regexp"
	"strings"
	"testing"
)

var (
	matchArm     = regexp.MustCompile(`([^{}]*?) =>`)
	constantName = regexp.MustCompile(`\b[A-Z][A-Z0-9_]*\b`)
)

func TestEveryConstantThatAPatternNamesIsDeclared(t *testing.T) {
	for code, named := range map[string]int{
		`const limit = 3; func main() { n := len("abc"); switch n { case limit: fmt.Println("x"); case 4: fmt.Println("y") } }`:                           1,
		`func main() { const limit = 3; n := len("abc"); switch n { case limit: fmt.Println("x"); case 4: fmt.Println("y") } }`:                           1,
		`const ( low uint8 = iota; high ); func main() { n := uint8(len("a")); switch n { case low, high: fmt.Println("x"); case 4: fmt.Println("y") } }`: 2,
		`const wide = 1 << 63; func main() { n := uint64(len("abc")); switch n { case wide: fmt.Println("x"); case 4: fmt.Println("y") } }`:               0,
		`const word = "abc"; func main() { s := "ab"; s += "c"; switch s { case word: fmt.Println("x"); case "d": fmt.Println("y") } }`:                   1,
		`const limit = 3; func main() { n := uint8(len("abc")); switch n { case limit: fmt.Println("x"); case 4: fmt.Println("y") } }`:                    0,
	} {
		rust := onOneLine(translated(t, code))
		if strings.Contains(rust, "#![deny") {
			t.Errorf("%s forbids a warning", code)
		}
		found := 0
		for _, arm := range matchArm.FindAllStringSubmatch(rust, -1) {
			for _, name := range constantName.FindAllString(arm[1], -1) {
				found++
				if !strings.Contains(rust, "const "+name+":") {
					t.Errorf("%s names %s in a pattern and doesn't declare it:\n%s", code, name, rust)
				}
			}
		}
		if found != named {
			t.Errorf("%s names %d constants in patterns, not %d:\n%s", code, found, named, rust)
		}
	}
}

func TestIntegerWithStringVerb(t *testing.T) {
	text := translated(t, `func main(){n:=-3;fmt.Printf("%s %s %s",n,byte(1),rune('a'))}`)
	for _, kind := range []string{"int", "uint8", "int32"} {
		if !strings.Contains(text, "%!s("+kind+"=") {
			t.Error(text)
		}
	}
}

func TestQuotedRune(t *testing.T) {
	text := translated(t, `func main(){r:=rune('x');fmt.Printf("%q",r)}`)
	if !strings.Contains(text, "{:?}") || !strings.Contains(text, "char::from_u32") {
		t.Fatal(text)
	}
}
