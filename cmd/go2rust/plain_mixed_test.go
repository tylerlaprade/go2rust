package main

import (
	"flag"
	"fmt"
	"math/rand/v2"
	"slices"
	"strings"
)

var randomUses = flag.Int("random-uses", 300, "how many programs to put together at random from the uses that are translated")

type surrounding struct{ name, before, after string }

var surroundings = []surrounding{
	{"in a switch with one case", "turn := 2; switch turn { case 2: ", " }"},
	{"in a case that is fallen into", "turn := 1; switch turn { case 1: fmt.Println(\"one\"); fallthrough; case 2: ", " }"},
	{"in an if with a header", "if turn := 2; turn > 1 { ", " }"},
}

var randomSurroundings = append([]surrounding{
	{"in a block", "{ ", " }"},
	{"in a loop", "for range 2 { ", " }"},
	{"in a default case", "turn := 3; switch turn { case 1: fmt.Println(\"one\"); default: ", " }"},
}, surroundings...)

func (s surrounding) around(body string) string { return s.before + body + s.after }

type sharedSteps struct {
	aside, call          string
	keep, kept, showKept string
	pointerToKept        string
	actsLike             string
}

var (
	recordSteps = sharedSteps{"pointer receiver", "POINTER.aside()", `kept := badge{"k", 1}`, "kept", "kept.name, kept.count", "&kept", "local"}
	listSteps   = sharedSteps{"list parameter", "aside(VALUE)", `kept := []string{"k", "l"}`, "kept", "len(kept), kept[0]", "", "list local"}
	wordSteps   = sharedSteps{"word parameter", "aside(VALUE)", `kept := "k"`, "kept", "kept", "", "word local"}
	crowdSteps  = sharedSteps{"crowd parameter", "aside(VALUE)", `kept := []badge{{"k", 1}, {"l", 2}}`, "kept", "kept[0].name, kept[1].count", "&kept[0]", "crowd local"}
	chainSteps  = sharedSteps{"link receiver", "VALUE.aside()", `kept := chain()`, "kept", "kept.value", "kept", "link local"}
)

func (s sharedSteps) asideOf(holders []holder, body string) string {
	h := holders[slices.IndexFunc(holders, func(h holder) bool { return h.name == s.aside })]
	h.program, _, _ = strings.Cut(h.program, "\n\nfunc main")
	return strings.Replace(filled(h, body), "use(", "aside(", 1)
}

func (s sharedSteps) onKept(body string) string {
	return filled(holder{s.actsLike, "BODY", s.kept, s.kept, s.pointerToKept}, body)
}

func randomCases(accepted func(holder, use string) bool) []heldCase {
	var all []heldCase
	groups := families()
	for seed := range *randomUses {
		random := rand.New(rand.NewPCG(uint64(seed), 0))
		for {
			from := groups[random.IntN(len(groups))]
			h := from.holders[random.IntN(len(from.holders))]
			openTo := func(holder string) []heldUse {
				var open []heldUse
				for _, use := range from.uses {
					if accepted(holder, from.prefix+use.name) {
						open = append(open, use)
					}
				}
				return open
			}
			open := openTo(h.name)
			if len(open) == 0 || from.leaves {
				continue
			}
			var steps, names []string
			aside, keeps := "", false
			for range 3 + random.IntN(3) {
				inside := randomSurroundings[random.IntN(len(randomSurroundings))]
				place := 0
				if from.shared.call != "" {
					place = random.IntN(4)
				}
				var use heldUse
				asides, kept := openTo(from.shared.aside), openTo(from.shared.actsLike)
				switch {
				case place == 1 && aside == "" && len(asides) > 0:
					use = asides[random.IntN(len(asides))]
					aside = "\n\n" + from.shared.asideOf(from.holders, inside.around(use.body))
					steps = append(steps, from.shared.call)
					names = append(names, use.name+" in a function of its own, "+inside.name)
					continue
				case place == 2 && len(kept) > 0:
					use, keeps = kept[random.IntN(len(kept))], true
					steps = append(steps, "{ "+from.shared.onKept(inside.around(use.body))+" }")
					names = append(names, use.name+" on a shared variable, "+inside.name)
					continue
				}
				use = open[random.IntN(len(open))]
				steps = append(steps, "{ "+inside.around(use.body)+" }")
				names = append(names, use.name+" "+inside.name)
			}
			if keeps {
				steps = append(append([]string{from.shared.keep}, steps...), "fmt.Println("+from.shared.showKept+")")
			}
			program := filled(h, strings.Join(steps, "\n\t")) + aside
			all = append(all, heldCase{h.name, fmt.Sprintf("random %d: %s", seed, strings.Join(names, ", ")), written(program, from.parts), false})
			break
		}
	}
	return all
}

var wordParts = map[string]string{
	"node":   "type node struct {\n\tname string\n\tnext *node\n}",
	"linked": "func linked() { n := &node{\"l\", nil}; m := &node{\"m\", n}; fmt.Println(m.next.name) }",
	"size":   "func size(s string) int { return len(s) }",
	"loud":   "func loud(s string) string { s += \"^\"; return s }",
	"first":  "func first(all []string) string { return all[0] }",
	"upper":  "func upper(s string) string { return strings.ToUpper(s) }",
}

func wordHolders() []holder {
	all := []holder{
		{"word local", "func main() {\n\tw := \"a\"\n\tBODY\n\tfmt.Println(w)\n}", "", "w", ""},
		{"word parameter", "func use(w string) {\n\tBODY\n\tfmt.Println(w)\n}\n\nfunc main() {\n\tuse(\"a\")\n}", "", "w", ""},
		{"word in a list", "func main() {\n\tall := []string{\"a\", \"b\"}\n\tBODY\n\tfmt.Println(all[0], all[1])\n}", "", "all[0]", ""},
		{"word in an array", "func main() {\n\tall := [2]string{\"a\", \"b\"}\n\tBODY\n\tfmt.Println(all[0], all[1])\n}", "", "all[0]", ""},
		{"word in a map", "func main() {\n\tall := map[string]string{\"k\": \"a\"}\n\tBODY\n\tfmt.Println(all[\"k\"])\n}", "", "all[\"k\"]", ""},
		{"word in a loop", "func main() {\n\tall := []string{\"a\", \"b\"}\n\tfor _, w := range all {\n\t\tBODY\n\t}\n\tfmt.Println(all[0])\n}", "", "w", ""},
		{"word in an if's header", "func main() {\n\tall := []string{\"a\", \"b\"}\n\tif w := all[0]; w != \"\" {\n\t\tBODY\n\t}\n\tfmt.Println(all[0])\n}", "", "w", ""},
		{"word in an else", "func main() {\n\tall := []string{\"a\", \"b\"}\n\tif w := all[0]; w == \"\" {\n\t\tfmt.Println(1)\n\t} else {\n\t\tBODY\n\t}\n\tfmt.Println(all[0])\n}", "", "w", ""},
		{"word in a switch's header", "func main() {\n\tall := []string{\"a\", \"b\"}\n\tswitch w := all[0]; len(w) {\n\tcase 1:\n\t\tBODY\n\tdefault:\n\t\tfmt.Println(2)\n\t}\n\tfmt.Println(all[0])\n}", "", "w", ""},
		{"word of a linked record", "func main() {\n\tn := node{name: \"a\"}\n\tBODY\n\tfmt.Println(n.name, n.next == nil)\n}", "", "n.name", ""},
		{"word of a linked record passed by value", "func use(n node) {\n\tBODY\n}\n\nfunc main() {\n\tn := node{name: \"a\"}\n\tuse(n)\n\tfmt.Println(n.name)\n}", "", "n.name", ""},
		{"word of a linked record when others are shared", "func main() {\n\tlinked()\n\tn := node{name: \"a\"}\n\tBODY\n\tfmt.Println(n.name)\n}", "", "n.name", ""},
		{"word of the next record", "func main() {\n\tn := &node{\"b\", &node{\"a\", nil}}\n\tBODY\n\tfmt.Println(n.next.name)\n}", "", "n.next.name", ""},
	}
	for _, name := range []string{"drop", "clone", "eq", "ne", "into", "as_ref", "borrow", "Default", "crate", "self", "super", "deref"} {
		all = append(all,
			holder{"field named " + name, "type foe struct {\n\t" + name + " string\n\tn int\n}\n\nfunc main() {\n\tf := foe{\"a\", 1}\n\tBODY\n\tfmt.Println(f." + name + ", f.n)\n}", "", "f." + name, ""},
			holder{"shared field named " + name, "type foe struct {\n\t" + name + " string\n\tn int\n}\n\nfunc main() {\n\tf := &foe{\"a\", 1}\n\tg := f\n\tg." + name + " = \"b\"\n\tBODY\n\tfmt.Println(f." + name + ", g.n)\n}", "", "f." + name, ""})
	}
	return all
}

var wordUses = append([]heldUse{
	readByte,
	{"print", `fmt.Println(VALUE, len(VALUE))`},
	{"copy, then change the copy", `c := VALUE; c += "c"; fmt.Println(c, VALUE)`},
	{"copy, then replace", `c := VALUE; VALUE = "n"; fmt.Println(c, VALUE)`},
	{"join", `s := VALUE + "!"; fmt.Println(s)`},
	{"join twice", `s := VALUE + "!" + VALUE; fmt.Println(s)`},
	{"join after", `s := "<" + VALUE; fmt.Println(s)`},
	{"join onto", `VALUE += "+"; fmt.Println(VALUE)`},
	{"join onto by name", `VALUE = VALUE + "+"; fmt.Println(VALUE)`},
	{"compare with a literal", `fmt.Println(VALUE == "a", VALUE != "", "b" < VALUE)`},
	{"compare with a variable", `want := "a"; fmt.Println(VALUE == want, want != VALUE)`},
	{"switch", `switch VALUE { case "a": fmt.Println(1); case "b", "c": fmt.Println(2); default: fmt.Println(3) }`},
	{"switch with one case", `switch VALUE { case "a": fmt.Println(1) }`},
	{"switch against a variable", `want := "a"; switch VALUE { case want: fmt.Println("found"); default: fmt.Println("none") }`},
	{"case of a switch", `want := "a"; switch want { case VALUE: fmt.Println("found"); default: fmt.Println("none") }`},
	{"case beside a literal", `want := "a"; switch want { case "z", VALUE: fmt.Println("found") }`},
	{"case of a loop's switch", `for _, want := range []string{"a", "b"} { switch want { case VALUE: fmt.Println("found", want) } }`},
	{"switch on nothing", `switch { case VALUE == "a": fmt.Println("a"); case VALUE != "": fmt.Println("more") }`},
	{"set in an if's header", `if x := VALUE; x != "" { fmt.Println(x, x + "!") }`},
	{"set in an if's header, then change", `if x := VALUE; x != "" { x += "!"; fmt.Println(x) }`},
	{"set in a switch's header", `switch x := VALUE; x { case "a": fmt.Println(x + "!"); default: fmt.Println(x) }`},
	{"set in an if's header, then replace", `if x := VALUE; x != "" { VALUE = "r"; fmt.Println(x, VALUE) }`},
	{"pass", `fmt.Println(size(VALUE), loud(VALUE))`},
	{"put in a list", `l := []string{VALUE, "z"}; l[0] += "l"; fmt.Println(l[0], first(l))`},
	{"put in a record", `n := node{VALUE, nil}; n.name += "l"; fmt.Println(n.name)`},
	{"write in upper case", `fmt.Println(strings.ToUpper(VALUE), upper(VALUE))`},
	{"write in upper case after an accent is added", `VALUE += "é"; fmt.Println(strings.ToUpper(VALUE), upper(VALUE))`},
	{"use as a map key", `m := map[string]int{}; m[VALUE]++; fmt.Println(m["a"])`},
	{"loop over", `for i, c := range VALUE { fmt.Println(i, c) }`},
	{"split and read", `parts := strings.Split(VALUE, ","); parts[0] += "p"; fmt.Println(len(parts), parts[0], VALUE)`},
	{"split and loop", `for i, x := range strings.Split(VALUE, "a") { fmt.Println(i, x == "", x + "!") }`},
	{"split, loop and keep", `var l []string; for _, x := range strings.Split(VALUE, ",") { l = append(l, x) }; fmt.Println(len(l), l[0])`},
	{"split, loop and change the piece", `for _, x := range strings.Split(VALUE, ",") { x += "!"; fmt.Println(x) }`},
	{"split, loop and change the text", `for _, x := range strings.Split(VALUE, ",") { VALUE += "," + x; fmt.Println(x, VALUE) }`},
	{"split, loop and find it", `for _, x := range strings.Split(VALUE, ",") { switch x { case VALUE: fmt.Println("whole"); default: fmt.Println("part") } }`},
	{"split in letters", `for i, x := range strings.Split(VALUE, "") { x += "'"; fmt.Println(i, x) }`},
	{"split and joined", `fmt.Println(strings.Join(strings.Split(VALUE, ""), "-"))`},
	{"join a list around it", `fmt.Println(strings.Join([]string{"x", VALUE}, VALUE))`},
}, smallTextUses("VALUE")...)

var wordFunctions = []holder{
	{"returned from a list", "func use(all []string) string {\n\tBODY\n\treturn \"none\"\n}\n\nfunc main() {\n\tfmt.Println(use([]string{\"a\", \"b\"}), use([]string{\"\", \"b\"}))\n}", "", "all[0]", ""},
	{"returned from a local list", "func use() string {\n\tall := []string{\"a\", \"b\"}\n\tBODY\n\treturn \"none\"\n}\n\nfunc main() {\n\tfmt.Println(use())\n}", "", "all[1]", ""},
	{"returned from a loop", "func use(all []string) string {\n\tfor _, w := range all {\n\t\tBODY\n\t}\n\treturn \"none\"\n}\n\nfunc main() {\n\tfmt.Println(use([]string{\"\", \"b\"}))\n}", "", "w", ""},
	{"returned from a field", "func (n *node) use() string {\n\tBODY\n\treturn \"none\"\n}\n\nfunc main() {\n\tn := node{name: \"a\"}\n\tfmt.Println(n.use(), n.name)\n}", "", "n.name", ""},
	{"returned from a value's field", "func (n node) use() string {\n\tBODY\n\treturn \"none\"\n}\n\nfunc main() {\n\tn := node{name: \"a\"}\n\tfmt.Println(n.use(), n.name)\n}", "", "n.name", ""},
	{"returned from a parameter", "func use(w string) string {\n\tBODY\n\treturn \"none\"\n}\n\nfunc main() {\n\tfmt.Println(use(\"a\"), use(\"\"))\n}", "", "w", ""},
}

var wordReturns = []heldUse{
	{"itself", `if VALUE != "" { return VALUE }`},
	{"joined", `if VALUE != "" { return VALUE + "!" }`},
	{"from an if's header", `if x := VALUE; x != "" { return x }`},
	{"joined from an if's header", `if x := VALUE; x != "" { return x + "!" }`},
	{"from an else", `if x := VALUE; x == "" { fmt.Println("empty") } else { return x }`},
	{"from a switch's header", `switch x := VALUE; x { case "a", "b": return x }`},
	{"from a switch", `switch VALUE { case "a": return VALUE; case "b": return VALUE + "b" }`},
	{"from a case it is", `want := "a"; switch want { case VALUE: return VALUE }`},
}

var crowdParts = map[string]string{
	"badge": recordParts["badge"],
	"stir":  recordParts["stir"],
	"bump":  recordParts["bump"],
	"grow":  recordParts["grow"],
	"shelf": "type shelf struct{ all []badge }",
	"at":    "func (s *shelf) at(i int) *badge { return &s.all[i] }",
	"pull":  "func (b *badge) pull(all []badge) { for _, o := range all { b.count += o.count } }",
	"gaze":  "func (b *badge) gaze(all []badge) int { return b.count + len(all) }",
	"each":  "func each(all []badge, p *badge) { for _, b := range all { p.count++; fmt.Println(b.name, b.count) } }",
	"total": "func total(all []badge) int { n := 0; for _, b := range all { n += b.count }; return n }",
	"with":  "func with(all []badge, b badge) int { b.count += 100; return b.count + all[0].count }",
}

var crowdHolders = []holder{
	{"crowd local", "func main() {\n\tall := []badge{{\"a\", 1}, {\"b\", 2}}\n\tBODY\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all", "all", "&all[0]"},
	{"crowd local, others shared", "func main() {\n\tstir()\n\tall := []badge{{\"a\", 1}, {\"b\", 2}}\n\tBODY\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all", "all", "&all[0]"},
	{"crowd parameter", "func use(all []badge) {\n\tBODY\n}\n\nfunc main() {\n\tall := []badge{{\"a\", 1}, {\"b\", 2}}\n\tuse(all)\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all", "all", "&all[0]"},
	{"crowd parameter, others shared", "func use(all []badge) {\n\tBODY\n}\n\nfunc main() {\n\tstir()\n\tall := []badge{{\"a\", 1}, {\"b\", 2}}\n\tuse(all)\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all", "all", "&all[0]"},
	{"crowd field", "func main() {\n\th := shelf{[]badge{{\"a\", 1}, {\"b\", 2}}}\n\tBODY\n\tfmt.Println(h.all[0].name, h.all[0].count, h.all[1].count)\n}", "h.all", "h.all", "&h.all[0]"},
	{"crowd field, others shared", "func main() {\n\tstir()\n\th := shelf{[]badge{{\"a\", 1}, {\"b\", 2}}}\n\tBODY\n\tfmt.Println(h.all[0].name, h.all[0].count, h.all[1].count)\n}", "h.all", "h.all", "&h.all[0]"},
	{"crowd field by a method", "func main() {\n\tstir()\n\th := shelf{[]badge{{\"a\", 1}, {\"b\", 2}}}\n\tBODY\n\tfmt.Println(h.all[0].name, h.all[0].count, h.all[1].count)\n}", "h.all", "h.all", "h.at(0)"},
	{"crowd field of a receiver", "func (h *shelf) use() {\n\tBODY\n}\n\nfunc main() {\n\th := shelf{[]badge{{\"a\", 1}, {\"b\", 2}}}\n\th.use()\n\tfmt.Println(h.all[0].name, h.all[0].count, h.all[1].count)\n}", "h.all", "h.all", "&h.all[0]"},
	{"crowd with two names", "func main() {\n\th := &shelf{[]badge{{\"a\", 1}, {\"b\", 2}}}\n\tg := h\n\tBODY\n\tfmt.Println(h.all[0].name, h.all[0].count, g.all[1].count)\n}", "g.all", "h.all", "&g.all[0]"},
	{"crowd with two names, others shared", "func main() {\n\tstir()\n\th := &shelf{[]badge{{\"a\", 1}, {\"b\", 2}}}\n\tg := h\n\tBODY\n\tfmt.Println(h.all[0].name, h.all[0].count, g.all[1].count)\n}", "g.all", "h.all", "&g.all[0]"},
	{"crowd with two names by a method", "func main() {\n\tstir()\n\th := &shelf{[]badge{{\"a\", 1}, {\"b\", 2}}}\n\tg := h\n\tBODY\n\tfmt.Println(h.all[0].name, h.all[0].count, g.all[1].count)\n}", "g.all", "h.all", "g.at(0)"},
}

var crowdUses = []heldUse{
	{"loop and read", `for i, b := range VALUE { fmt.Println(i, b.name, b.count) }`},
	{"loop and change the copy", `for _, b := range VALUE { b.count = 7; b.name += "c"; fmt.Println(b.name, b.count) }`},
	{"loop and set an item", `for _, b := range VALUE { FIELD[0].count = 7; FIELD[0].name = "s"; fmt.Println(b.name, b.count) }`},
	{"loop and set this item", `for i, b := range VALUE { FIELD[i].count += 2; fmt.Println(b.name, b.count) }`},
	{"loop and replace this item", `for i, b := range VALUE { FIELD[i] = badge{"r", 5}; fmt.Println(b.name, b.count) }`},
	{"loop and call on an item", `for _, b := range VALUE { FIELD[0].bump(); fmt.Println(b.name, b.count) }`},
	{"loop and call on this item", `for i, b := range VALUE { FIELD[i].bump(); fmt.Println(b.name, b.count) }`},
	{"loop and set through a pointer", `for _, b := range VALUE { POINTER.count = 9; fmt.Println(b.count) }`},
	{"loop and lend an item", `for _, b := range VALUE { grow(POINTER); fmt.Println(b.name, b.count) }`},
	{"loop and keep the last", `last := badge{}; for _, b := range VALUE { last = b; FIELD[1].count++ }; fmt.Println(last.name, last.count)`},
	{"loop and lend to all", `for _, b := range VALUE { each(VALUE, POINTER); fmt.Println(b.count) }`},
	{"loop and append", `for _, b := range VALUE { VALUE = append(VALUE, b) }; fmt.Println(len(VALUE), len(FIELD))`},
	{"loop and leave", `for _, b := range VALUE { if b.count > 0 { FIELD[0].count = 0; fmt.Println(b.count); break } }`},
	{"lend an item its list", `VALUE[0].pull(VALUE)`},
	{"lend each item its list", `for i := range VALUE { VALUE[i].pull(VALUE) }`},
	{"lend an item its list to read", `fmt.Println(VALUE[0].gaze(VALUE))`},
	{"lend a list and its item", `each(VALUE, POINTER)`},
	{"pass a list and a copy of its item", `fmt.Println(with(VALUE, VALUE[1]))`},
	{"set an item from its list", `VALUE[0].count = total(VALUE) + VALUE[1].count`},
	{"set an item from a call that changes it", `VALUE[0].count += VALUE[0].bump() + total(VALUE)`},
	{"swap", `VALUE[0], VALUE[1] = VALUE[1], VALUE[0]; fmt.Println(FIELD[0].name)`},
	{"compare items", `switch VALUE[0] { case VALUE[1]: fmt.Println("same"); default: fmt.Println("other") }; fmt.Println(VALUE[0] == VALUE[1])`},
	{"compare pointers to items", `switch &VALUE[0] { case &VALUE[1]: fmt.Println("same"); case &FIELD[0]: fmt.Println("this") }`},
}

func smallTextUses(text string) []heldUse {
	uses := []heldUse{
		{"repeat", `fmt.Println(strings.Repeat(VALUE, 2))`},
		{"replace all", `fmt.Println(strings.ReplaceAll(VALUE, "a", VALUE))`},
		{"replace once", `fmt.Println(strings.Replace(VALUE, "a", "b", 1))`},
		{"trim prefix", `fmt.Println(strings.TrimPrefix(VALUE, "a"))`},
		{"trim suffix", `fmt.Println(strings.TrimSuffix(VALUE, "d"))`},
		{"lowercase", `fmt.Println(strings.ToLower(VALUE))`},
		{"parse decimal length", `if n, err := strconv.ParseInt(strconv.Itoa(len(VALUE)), 10, 64); err == nil { fmt.Println(n) }`},
		{"parse decimal", `if n, err := strconv.ParseInt(VALUE, 10, 64); err == nil && n > 1 { fmt.Println(n) } else { fmt.Println("no") }`},
	}
	for i := range uses {
		uses[i].body = strings.ReplaceAll(uses[i].body, "VALUE", text)
	}
	return uses
}
