package main

import (
	"regexp"
	"slices"
	"strings"
)

var namesItAgain = regexp.MustCompile(`(VALUE|POINTER)[^;]*:=|POINTER = `)

type lockedKind struct {
	prefix, typ, first, show string
	uses                     []heldUse
	parts                    map[string]string
}

func lockFamilies() []family {
	kinds := []lockedKind{
		{"lock number: ", "int", "47", "s.v", lockedNumberUses, lockedParts},
		{"lock text: ", "string", `"a"`, "s.v", wordUses, wordParts},
		{"lock list: ", "[]string", `[]string{"a", "b"}`, "len(s.v), s.v[0]", slices.Concat(lockedListUses, listUses), listParts},
		{"lock record: ", "badge", `badge{"a", 1}`, "s.v.name, s.v.count", slices.DeleteFunc(slices.Clone(recordUses), func(use heldUse) bool { return namesItAgain.MatchString(use.body) }), recordParts},
		{"lock record with a list: ", "crate", `crate{3, []int{1}}`, "s.v.n, len(s.v.items)", lockedCrateUses, lockedParts},
	}
	var all []family
	for _, kind := range kinds {
		all = append(all, family{prefix: kind.prefix, holders: lockHolders(kind), uses: kind.uses, parts: kind.parts})
	}
	return append(all, family{prefix: "lock return: ", holders: lockReturners, uses: lockReturns, parts: lockedParts, leaves: true})
}

func lockHolders(kind lockedKind) []holder {
	fill := func(program string) string {
		return strings.NewReplacer("TYPE", kind.typ, "FIRST", kind.first, "SHOW", kind.show).Replace(program)
	}
	const store = "type store struct {\n\tmu sync.Mutex\n\tv  TYPE\n}\n\nfunc (s *store) show() {\n\ts.mu.Lock()\n\tdefer s.mu.Unlock()\n\tfmt.Println(SHOW)\n}\n\n"
	return []holder{
		{"receiver that locks", fill(store + "func (s *store) use() {\n\ts.mu.Lock()\n\tdefer s.mu.Unlock()\n\tBODY\n}\n\nfunc main() {\n\ts := &store{v: FIRST}\n\ts.use()\n\ts.show()\n}"), "s.v", "s.v", "&s.v"},
		{"locked parameter beside a local of its name", fill(store + "func use(s *store) {\n\tv := 2\n\ts.mu.Lock()\n\tdefer s.mu.Unlock()\n\tBODY\n\tfmt.Println(v)\n}\n\nfunc main() {\n\ts := &store{v: FIRST}\n\tuse(s)\n\ts.show()\n}"), "s.v", "s.v", "&s.v"},
		{"locked local with the lock embedded", fill("type store struct {\n\tsync.Mutex\n\tv TYPE\n}\n\nfunc main() {\n\ts := store{v: FIRST}\n\ts.Lock()\n\tdefer s.Unlock()\n\tBODY\n\tfmt.Println(SHOW)\n}"), "s.v", "s.v", "&s.v"},
	}
}

var lockedParts = map[string]string{
	"people": "const people = 4",
	"half":   "func half(n int) int { return n / 2 }",
	"raise":  "func raise(n *int) int { *n += 3; return *n }",
	"crate":  "type crate struct {\n\tn     int\n\titems []int\n}\n\nfunc (c *crate) add(n int) int { c.n += n; return c.n }\n\nfunc (c *crate) put(n int) { c.items = append(c.items, n) }\n\nfunc (c crate) size() int { return len(c.items) + c.n }",
	"tally":  "type tally struct {\n\tmu sync.Mutex\n\tn  int\n}\n\nfunc (t *tally) value() int {\n\tt.mu.Lock()\n\tdefer t.mu.Unlock()\n\treturn t.n\n}",
}

var lockedNumberUses = []heldUse{
	{"read", `fmt.Println(VALUE, VALUE+1, -VALUE)`},
	{"set", `VALUE = 5`},
	{"add", `VALUE += 2; VALUE++; VALUE--`},
	{"add itself", `VALUE += VALUE`},
	{"divide by a variable", `n := 4; VALUE /= n; fmt.Println(VALUE/n, VALUE%n)`},
	{"divide by a constant", `VALUE /= people; fmt.Println(VALUE / people)`},
	{"take the rest by a variable", `n := 4; VALUE %= n; fmt.Println(VALUE % n)`},
	{"clear bits", `n := 3; VALUE &^= n; fmt.Println(VALUE &^ 8)`},
	{"shift", `n := 2; VALUE <<= n; fmt.Println(VALUE >> n)`},
	{"multiply a sum", `VALUE = (VALUE + 1) * VALUE`},
	{"compare", `fmt.Println(VALUE > 3, VALUE == VALUE)`},
	{"pass", `fmt.Println(half(VALUE)); VALUE = half(VALUE)`},
	{"lend", `fmt.Println(raise(&VALUE))`},
	{"loop up to", `n := 0; for i := 0; i < VALUE; i++ { n += i }; fmt.Println(n)`},
	{"switch on", `switch VALUE { case 47: fmt.Println("first"); default: fmt.Println("other") }`},
	{"convert", `fmt.Println(float64(VALUE)/2, uint8(VALUE))`},
	{"index by", `l := make([]int, 90); l[VALUE%90] = 1; fmt.Println(l[VALUE%90])`},
	{"copy, then change", `c := VALUE; VALUE = 3; fmt.Println(c)`},
}

var lockedListUses = []heldUse{
	{"append its own length", `VALUE = append(VALUE, named(len(VALUE)+1)); fmt.Println(VALUE[2])`},
	{"append its own last item", `VALUE = append(VALUE, VALUE[len(VALUE)-1]); fmt.Println(VALUE[2])`},
	{"join with an index", `text := ""; for i, w := range VALUE { if i > 0 { text += ", " }; text += w }; fmt.Println(text)`},
}

var lockedCrateUses = []heldUse{
	{"append its own field", `VALUE.items = append(VALUE.items, VALUE.n); fmt.Println(VALUE.items[1])`},
	{"append its list's length", `VALUE.items = append(VALUE.items, len(VALUE.items)); fmt.Println(VALUE.items[1])`},
	{"call with its own field", `fmt.Println(VALUE.add(VALUE.n))`},
	{"call with its list's length", `VALUE.put(len(VALUE.items)); fmt.Println(VALUE.size())`},
	{"divide its field by a variable", `n := 2; VALUE.n /= n; fmt.Println(VALUE.n)`},
	{"divide its item by its field", `VALUE.items[0] /= VALUE.n; fmt.Println(VALUE.items[0])`},
	{"set its field from its item", `VALUE.n = VALUE.items[0]`},
	{"set its item at its field", `VALUE.items[VALUE.n-3] = VALUE.n; fmt.Println(VALUE.items[0])`},
	{"loop over its list and add", `for _, x := range VALUE.items { VALUE.n += x }`},
	{"loop over its list with an index", `for i, x := range VALUE.items { fmt.Println(i, x) }`},
}

var lockReturners = []holder{
	{"receiver given back", "func (t *tally) use() *tally {\n\tt.mu.Lock()\n\tdefer t.mu.Unlock()\n\tt.n += 2\n\tBODY\n\treturn t\n}\n\nfunc main() {\n\tt := &tally{n: 1}\n\tfmt.Println(t.use().use().value(), t.value())\n}", "", "t", ""},
	{"parameter given back", "func use(t *tally) *tally {\n\tt.mu.Lock()\n\tdefer t.mu.Unlock()\n\tt.n += 2\n\tBODY\n\treturn t\n}\n\nfunc main() {\n\tt := &tally{n: 1}\n\tfmt.Println(use(use(t)).value(), t.value())\n}", "", "t", ""},
}

var lockReturns = []heldUse{
	{"return the record", `return VALUE`},
	{"return the record early", `if VALUE.n > 3 { return VALUE }; VALUE.n++; return VALUE`},
	{"return another record", `return &tally{n: VALUE.n}`},
}
