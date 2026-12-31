package plain

import (
	"strings"
	"testing"
)

func TestNamesThatRustWouldWriteAsOneAreFound(t *testing.T) {
	for what, c := range map[string]struct{ code, clash string }{
		"two functions":                       {`func Get() int { return 1 }; func get() int { return 2 }; func main() { println(Get(), get()) }`, "Get and get as one name, get"},
		"two types":                           {`type Point struct{ X int }; type point struct{ X int }; func main() { a, b := Point{1}, point{2}; println(a.X, b.X) }`, "Point and point as one name, Point"},
		"two constants":                       {`const MaxSize, maxSize = 1, 2; func main() { println(MaxSize, maxSize) }`, "MaxSize and maxSize as one name, MAX_SIZE"},
		"two methods":                         {`type T int; func (t T) Get() int { return 1 }; func (t T) get() int { return 2 }; func main() { t := T(1); println(t.Get(), t.get()) }`, "Get and get as one name, get"},
		"two fields":                          {`type T struct{ N, n int }; func main() { t := T{1, 2}; println(t.N, t.n) }`, "N and n as one name, n"},
		"a local over a local":                {`func main() { userID := 1; { userId := 2; println(userID, userId) } }`, "userID and userId as one name, user_id"},
		"a later local of the same block":     {`func main() { userID := 1; userId := 2; println(userID, userId) }`, "userID and userId as one name, user_id"},
		"a local over a parameter":            {`func f(userID int) { for userId := 0; userId < 2; userId++ { println(userID) } }; func main() { f(1) }`, "userID and userId as one name, user_id"},
		"a local over a function":             {`func Next() int { return 1 }; func main() { next := 5; println(next, Next()) }`, "Next and next as one name, next"},
		"a local constant over the package's": {`const Size = 1; func main() { const size = 2; println(Size, size) }`, "Size and size as one name, SIZE"},
		"a local type over the package's":     {`type Point struct{ X int }; func main() { type point struct{ X int }; a, b := Point{1}, point{2}; println(a.X, b.X) }`, "Point and point as one name, Point"},
	} {
		out := Emit(checked(t, "package main\n"+c.code))
		found := false
		for _, r := range out.Refusals {
			found = found || strings.Contains(r.Reason, c.clash)
		}
		if !found {
			t.Errorf("%s: %v", what, out.Refusals)
		}
	}
}

func TestNamesThatOnlyLookAlikeStand(t *testing.T) {
	for what, code := range map[string]string{
		"a local named as a constant":        `const limit = 3; func f(limit int) int { return limit }; func main() { println(f(1), limit) }`,
		"Go's own shadowing":                 `func main() { n := 1; { n := 2; println(n) }; println(n) }`,
		"names that are never both in reach": `func main() { { userID := 1; println(userID) }; { userId := 2; println(userId) } }`,
		"a field and a method":               `type T struct{ n int }; func (t T) N() int { return t.n }; func main() { t := T{1}; println(t.N(), t.n) }`,
		"a type and a function":              `type point struct{ X int }; func Point() int { return 1 }; func main() { p := point{2}; println(p.X, Point()) }`,
		"a local whose value uses the other": `func Next() int { return 1 }; func main() { next := Next(); println(next) }`,
	} {
		for _, r := range Emit(checked(t, "package main\n"+code)).Refusals {
			if strings.Contains(r.Reason, "as one name") {
				t.Errorf("%s: %s", what, r.Reason)
			}
		}
	}
}

func TestLabelsStayApart(t *testing.T) {
	for _, c := range []struct{ code, want string }{
		{`outerLoop: for i := 0; i < 3; i++ { for { continue outerLoop } }`, "break 'outer_loop_body;"},
		{`Loop: for { for { break Loop } }`, "break 'loop_;"},
		{`outerLoop: for { OuterLoop: for { for { if true { break outerLoop }; break OuterLoop } } }`, "break 'outerLoop;"},
		{`outerLoop: for { OuterLoop: for { for { if true { break outerLoop }; break OuterLoop } } }`, "break 'OuterLoop;"},
	} {
		out := Emit(checked(t, "package main\nfunc main() { "+c.code+" }"))
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		if rust := out.Files[0].Rust; !strings.Contains(rust, c.want) {
			t.Errorf("missing %s in %s", c.want, rust)
		}
	}
}
