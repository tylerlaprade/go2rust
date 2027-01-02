package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"

	"go2rust/plain"
)

var updateUses = flag.Bool("update-uses", false, "write the uses a plain program refuses")

const howToAddARow = `To add a row, put a holder or a use in one of the families in families(), or add a family of your own.
A holder is a program with BODY where the use goes, and the Go that names the value it holds.
A use is the Go for BODY, with VALUE where that value goes.
Each holder is tried with each use of its family, alone, inside other statements, mixed at random, also on a variable and in a function that the steps share, and with everything but main in a second package, called from both.
A name found in the family's parts brings its declaration along, and the imports are added for you.
A program that fits no family goes in toldPrograms, whole. Any program can read lines.txt and rough.txt.
Then run this test with -update-uses, and read what changed in testdata/plain_uses_refused.txt.`

type holder struct{ name, program, field, value, pointer string }

type heldUse struct{ name, body string }

var readByte = heldUse{"read a byte", `if (VALUE) != "" { fmt.Println((VALUE)[0]) }`}

type family struct {
	prefix  string
	holders []holder
	uses    []heldUse
	parts   map[string]string
	leaves  bool
	shared  sharedSteps
}

func families() []family {
	return slices.Concat([]family{
		{prefix: "", holders: recordHolders, uses: recordUses, parts: recordParts, shared: recordSteps},
		{prefix: "text: ", holders: textHolders(), uses: append(textUses, smallTextUses("string(VALUE)")...), parts: textParts},
		{prefix: "list: ", holders: listHolders, uses: listUses, parts: listParts, shared: listSteps},
		{prefix: "map: ", holders: mapHolders, uses: mapUses, parts: mapParts},
		{prefix: "word: ", holders: wordHolders(), uses: wordUses, parts: wordParts, shared: wordSteps},
		{prefix: "return: ", holders: wordFunctions, uses: wordReturns, parts: wordParts, leaves: true},
		{prefix: "crowd: ", holders: crowdHolders, uses: crowdUses, parts: crowdParts, shared: crowdSteps},
		{prefix: "choice: ", holders: choiceHolders, uses: choiceUses, parts: choiceParts},
		{prefix: "chain: ", holders: chainHolders, uses: chainUses, parts: chainParts, shared: chainSteps},
		{prefix: "line: ", holders: lineHolders(), uses: lineUses, parts: lineParts},
		{prefix: "path: ", holders: pathHolders, uses: pathUses},
		{prefix: "error: ", holders: returnedErrors(), uses: returnedErrorUses, parts: recordParts},
		{prefix: "owned: ", holders: ownedHolders, uses: ownedUses, parts: ownedParts},
		{prefix: "owner: ", holders: ownedHolders[2:], uses: boxUses, parts: ownedParts},
		{prefix: "tree: ", holders: treeHolders, uses: treeUses, parts: treeParts},
		{prefix: "parallel: ", holders: parallelHolders, uses: parallelUses},
	}, lockFamilies(), packageFamilies())
}

var filesToRead = map[string]string{"lines.txt": "a\nbb\n\nlast", "rough.txt": roughLines}

type heldCase struct {
	name, use, source string
	apart             bool
}

type caseResult struct{ wrong, refused string }

var (
	usesWord    = regexp.MustCompile(`\w+`)
	usesMark    = regexp.MustCompile(`/\*\x01.*?\*/`)
	usesPackage = regexp.MustCompile(`(?m)^package main$`)
	usesMain    = regexp.MustCompile(`(?m)^func main\(\)`)
	usesCase    = regexp.MustCompile(`case_\d+`)
	usesFolder  = regexp.MustCompile(`held/case_\d+(/` + shelfPackage + `)?\.`)
	usesRust    = regexp.MustCompile(`(?m)^fn main\(\)`)
)

var recordParts = map[string]string{
	"badge":   "type badge struct {\n\tname  string\n\tcount int\n}",
	"box":     "type box struct {\n\tb badge\n\tn int\n}",
	"link":    "type link struct {\n\tb *badge\n\tn int\n}",
	"outer":   "type outer struct {\n\tbadge\n\tn int\n}",
	"size":    "func (b badge) size() int { return len(b.name) + b.count }",
	"spend":   "func (b badge) spend() int { b.count -= 3; return b.count }",
	"bump":    "func (b *badge) bump() int { b.count++; b.name += \"!\"; return b.count }",
	"peek":    "func (b *badge) peek() int { return b.count * 10 }",
	"note":    "func (b *badge) note(s string) { b.count += len(s) }",
	"Clone":   "func (b *badge) Clone() *badge { return &badge{b.name, b.count} }",
	"Borrow":  "func (b *badge) Borrow() int { b.count += 50; return b.count }",
	"Into":    "func (b badge) Into() int { return b.count + 60 }",
	"Eq":      "func (b *badge) Eq(c *badge) bool { return b.count == c.count }",
	"Drop":    "func (b *badge) Drop() { b.count = 0 }",
	"Default": "func (b badge) Default() int { return 70 + b.count }",
	"taken":   "func taken(b badge) int { b.count += 100; return b.count }",
	"look":    "func look(b *badge) int { return b.count + 1 }",
	"grow":    "func grow(b *badge) int { b.count += 7; b.name += \"+\"; return b.count }",
	"shout":   "func shout(b *badge) int { s := b.name + \"!\"; return len(s) }",
	"spread":  "func spread(b badge, s string, n int) string { b.name += s; if n > 0 { b.name += \"n\" }; return b.name + s }",
	"both":    "func both(b badge, c *badge) int { c.count += 5; return b.count }",
	"words":   "func words(s string, b *badge) string { b.name = \"new\"; return s }",
	"give":    "func give(b badge) badge { return b }",
	"keep":    "func keep(b *badge) *badge { return b }",
	"find":    "func find(n int) *badge { if n > 0 { return &badge{\"a\", n} }; return nil }",
	"fresh":   "func fresh() *badge { return &badge{\"a\", 1} }",
	"raised":  "func raised(b badge) (badge, int) { b.count++; return b, 4 }",
	"second":  "func second(b badge) (int, badge) { b.count++; return 4, b }",
	"beside":  "func beside(b badge) (badge, string) { b.count++; b.name += \"b\"; return b, b.name }",
	"doubled": "func doubled(b badge) (badge, badge) { b.count++; return b, b }",
	"chosen":  "func chosen(b badge) badge { switch b.name { case \"a\": b.count++; return b }; return badge{b.name, 80} }",
	"lost":    "type lost string\n\nfunc (l lost) Error() string { return string(l) }",
	"sure":    "func sure(b badge) (badge, error) { if b.count > 1 { return badge{}, lost(\"high \" + b.name) }; b.count++; return b, nil }",
	"held":    "func held(b *badge) error { if b.count > 1 { return lost(\"high\") }; b.count = 2; return nil }",
	"value":   "func value() badge { return badge{\"a\", 1} }",
	"loud":    "func (b *badge) loud() string { b.name += \"^\"; return b.name }",
	"stir":    "func stir() { one := &badge{\"s\", 1}; two := one; two.count = 2; two.name = \"t\"; fmt.Println(one.name, one.count) }",
}

var recordHolders = []holder{
	{"local", "func main() {\n\tb := badge{\"a\", 1}\n\tBODY\n\tfmt.Println(b.name, b.count)\n}", "b", "b", "&b"},
	{"made pointer", "func main() {\n\tb := &badge{\"a\", 1}\n\tBODY\n\tfmt.Println(b.name, b.count)\n}", "b", "*b", "b"},
	{"returned pointer", "func main() {\n\tb := fresh()\n\tBODY\n\tfmt.Println(b.name, b.count)\n}", "b", "*b", "b"},
	{"shared pointer", "func main() {\n\tb := &badge{\"a\", 1}\n\tother := b\n\tBODY\n\tfmt.Println(b.name, b.count, other.name, other.count)\n}", "b", "*b", "b"},
	{"address of a local", "func main() {\n\tx := badge{\"a\", 1}\n\tb := &x\n\tBODY\n\tfmt.Println(b.name, b.count, x.name, x.count)\n}", "b", "*b", "b"},
	{"pointer parameter", "func use(b *badge) {\n\tBODY\n}\n\nfunc main() {\n\tx := badge{\"a\", 1}\n\tuse(&x)\n\tfmt.Println(x.name, x.count)\n}", "b", "*b", "b"},
	{"value parameter", "func use(b badge) {\n\tBODY\n\tfmt.Println(b.name, b.count)\n}\n\nfunc main() {\n\tx := badge{\"a\", 1}\n\tuse(x)\n\tfmt.Println(x.name, x.count)\n}", "b", "b", "&b"},
	{"pointer receiver", "func (b *badge) use() {\n\tBODY\n}\n\nfunc main() {\n\tx := badge{\"a\", 1}\n\tx.use()\n\tfmt.Println(x.name, x.count)\n}", "b", "*b", "b"},
	{"value receiver", "func (b badge) use() {\n\tBODY\n\tfmt.Println(b.name, b.count)\n}\n\nfunc main() {\n\tx := badge{\"a\", 1}\n\tx.use()\n\tfmt.Println(x.name, x.count)\n}", "b", "b", "&b"},
	{"list item", "func main() {\n\tall := []badge{{\"a\", 1}, {\"b\", 2}}\n\tBODY\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all[0]", "all[0]", "&all[0]"},
	{"item of a list of pointers", "func main() {\n\tall := []*badge{{\"a\", 1}, {\"b\", 2}}\n\tBODY\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all[0]", "*all[0]", "all[0]"},
	{"item at a loop's index", "func main() {\n\tall := []badge{{\"a\", 1}, {\"b\", 2}}\n\tfor i := range all {\n\t\tBODY\n\t}\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all[i]", "all[i]", "&all[i]"},
	{"pointer at a loop's index", "func main() {\n\tall := []*badge{{\"a\", 1}, {\"b\", 2}}\n\tfor i := range all {\n\t\tBODY\n\t}\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all[i]", "*all[i]", "all[i]"},
	{"loop value", "func main() {\n\tall := []badge{{\"a\", 1}, {\"b\", 2}}\n\tfor _, b := range all {\n\t\tBODY\n\t\tfmt.Println(b.count)\n\t}\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "b", "b", "&b"},
	{"loop pointer", "func main() {\n\tall := []*badge{{\"a\", 1}, {\"b\", 2}}\n\tfor _, b := range all {\n\t\tBODY\n\t\tfmt.Println(b.count)\n\t}\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "b", "*b", "b"},
	{"loop pointer tested for nil", "func main() {\n\tall := []*badge{{\"a\", 1}, {\"b\", 2}}\n\tfor _, b := range all {\n\t\tif b != nil {\n\t\t\tBODY\n\t\t}\n\t}\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "b", "*b", "b"},
	{"loop pointer that can be nil", "func main() {\n\tall := []*badge{{\"a\", 1}, nil}\n\tfor _, b := range all {\n\t\tif b == nil {\n\t\t\tcontinue\n\t\t}\n\t\tBODY\n\t}\n\tfmt.Println(all[0].name, all[0].count)\n}", "b", "*b", "b"},
	{"array item", "func main() {\n\tall := [2]badge{{\"a\", 1}}\n\tBODY\n\tfmt.Println(all[0].name, all[0].count, all[1].count)\n}", "all[0]", "all[0]", "&all[0]"},
	{"row item", "func main() {\n\tall := [][]badge{{{\"a\", 1}}}\n\tBODY\n\tfmt.Println(all[0][0].name, all[0][0].count)\n}", "all[0][0]", "all[0][0]", "&all[0][0]"},
	{"map value", "func main() {\n\tall := map[string]badge{\"a\": {\"a\", 1}}\n\tBODY\n\tfmt.Println(all[\"a\"].name, all[\"a\"].count)\n}", "all[\"a\"]", "all[\"a\"]", "&all[\"a\"]"},
	{"field", "func main() {\n\tr := box{badge{\"a\", 1}, 0}\n\tBODY\n\tfmt.Println(r.b.name, r.b.count)\n}", "r.b", "r.b", "&r.b"},
	{"pointer field", "func main() {\n\tr := link{&badge{\"a\", 1}, 0}\n\tBODY\n\tfmt.Println(r.b.name, r.b.count)\n}", "r.b", "*r.b", "r.b"},
	{"field of a shared record", "func main() {\n\tr := &box{badge{\"a\", 1}, 0}\n\tother := r\n\tBODY\n\tfmt.Println(r.b.name, r.b.count, other.b.count)\n}", "r.b", "r.b", "&r.b"},
	{"pointer field of a shared record", "func main() {\n\tr := &link{&badge{\"a\", 1}, 0}\n\tother := r\n\tBODY\n\tfmt.Println(r.b.name, r.b.count, other.b.count)\n}", "r.b", "*r.b", "r.b"},
	{"field of a receiver", "func (r *box) use() {\n\tBODY\n}\n\nfunc main() {\n\tr := box{badge{\"a\", 1}, 0}\n\tr.use()\n\tfmt.Println(r.b.name, r.b.count)\n}", "r.b", "r.b", "&r.b"},
	{"pointer field of a receiver", "func (r *link) use() {\n\tBODY\n}\n\nfunc main() {\n\tr := link{&badge{\"a\", 1}, 0}\n\tr.use()\n\tfmt.Println(r.b.name, r.b.count)\n}", "r.b", "*r.b", "r.b"},
	{"field of a list item", "func main() {\n\tall := []box{{badge{\"a\", 1}, 0}}\n\tBODY\n\tfmt.Println(all[0].b.name, all[0].b.count)\n}", "all[0].b", "all[0].b", "&all[0].b"},
	{"embedded", "func main() {\n\to := outer{badge{\"a\", 1}, 0}\n\tBODY\n\tfmt.Println(o.name, o.count)\n}", "o", "o.badge", "&o.badge"},
	{"embedded in a shared record", "func main() {\n\to := &outer{badge{\"a\", 1}, 0}\n\tother := o\n\tBODY\n\tfmt.Println(o.name, o.count, other.count)\n}", "o", "o.badge", "&o.badge"},
	{"tested for nil", "func main() {\n\tb := find(1)\n\tif b != nil {\n\t\tBODY\n\t}\n\tfmt.Println(b.name, b.count)\n}", "b", "*b", "b"},
	{"left when nil", "func main() {\n\tb := find(1)\n\tif b == nil {\n\t\treturn\n\t}\n\tBODY\n\tfmt.Println(b.name, b.count)\n}", "b", "*b", "b"},
	{"may be nil", "func main() {\n\tb := find(1)\n\tBODY\n\tfmt.Println(b.name, b.count)\n}", "b", "*b", "b"},
	{"nil", "func main() {\n\tb := find(0)\n\tBODY\n\tfmt.Println(b.name, b.count)\n}", "b", "*b", "b"},
	{"field tested for nil", "func main() {\n\tr := link{find(1), 0}\n\tif r.b != nil {\n\t\tBODY\n\t}\n\tfmt.Println(r.b.name, r.b.count)\n}", "r.b", "*r.b", "r.b"},
	{"field of a receiver tested for nil", "func (r *link) use() {\n\tif r.b != nil {\n\t\tBODY\n\t}\n}\n\nfunc main() {\n\tr := link{find(1), 0}\n\tr.use()\n\tfmt.Println(r.b.name, r.b.count)\n}", "r.b", "*r.b", "r.b"},
	{"address in a list", "func main() {\n\tall := []badge{{\"a\", 1}, {\"b\", 2}}\n\tb := &all[0]\n\tBODY\n\tfmt.Println(all[0].name, all[0].count, b.count)\n}", "b", "*b", "b"},
	{"address in a field", "func main() {\n\tr := box{badge{\"a\", 1}, 0}\n\tb := &r.b\n\tBODY\n\tfmt.Println(r.b.name, r.b.count, b.count)\n}", "b", "*b", "b"},
	{"returned value", "func main() {\n\tBODY\n\tfmt.Println(\"end\")\n}", "value()", "value()", "&value()"},
	{"local returned by its address", "func use() *badge {\n\tb := badge{\"a\", 1}\n\tBODY\n\treturn &b\n}\n\nfunc main() {\n\tc := use()\n\tfmt.Println(c.name, c.count)\n}", "b", "b", "&b"},
	{"local returned beside a result", "func use() (*badge, int) {\n\tb := badge{\"a\", 1}\n\tif b.count == 0 {\n\t\treturn &b, 0\n\t}\n\tBODY\n\treturn &b, 1\n}\n\nfunc main() {\n\tc, n := use()\n\tfmt.Println(c.name, c.count, n)\n}", "b", "b", "&b"},
	{"value parameter returned by its address", "func use(b badge) *badge {\n\tBODY\n\treturn &b\n}\n\nfunc main() {\n\tx := badge{\"a\", 1}\n\tc := use(x)\n\tfmt.Println(x.name, x.count, c.name, c.count)\n}", "b", "b", "&b"},
	{"pointer from a call", "func main() {\n\tBODY\n\tfmt.Println(\"end\")\n}", "fresh()", "*fresh()", "fresh()"},
}

var recordUses = []heldUse{
	{"read a field", `fmt.Println(FIELD.name, FIELD.count)`},
	{"set a field", `FIELD.count = 5; FIELD.name = "set"`},
	{"add to a field", `FIELD.count += 2; FIELD.count++; FIELD.name += "?"`},
	{"copy, then change the copy", `c := VALUE; c.count = 9; c.name = "c"; fmt.Println(c.name, c.count)`},
	{"copy, then change the original", `c := VALUE; FIELD.count = 3; FIELD.name = "o"; fmt.Println(c.name, c.count)`},
	{"declare a copy", `var c badge = VALUE; c.count++; fmt.Println(c.count)`},
	{"point it at another", `POINTER = fresh(); FIELD.count++`},
	{"point it at another beside a new variable", `POINTER, n := fresh(), 5; FIELD.count++; fmt.Println(n)`},
	{"replace", `VALUE = badge{"z", 8}`},
	{"replace with a copy", `c := badge{"z", 8}; VALUE = c; c.count = 1; fmt.Println(c.count)`},
	{"replace beside a new variable", `VALUE, n := badge{"z", 8}, 5; fmt.Println(n)`},
	{"replace beside a new variable that reads it", `VALUE, n := badge{"z", 8}, FIELD.count; fmt.Println(n)`},
	{"replace from a call beside a new variable", `VALUE, n := raised(VALUE); fmt.Println(n)`},
	{"replace from a call after a new variable", `n, VALUE := second(VALUE); fmt.Println(n)`},
	{"replace beside another variable", `n := 0; VALUE, n = badge{"z", 8}, FIELD.bump(); fmt.Println(n)`},
	{"replace from a call beside another variable", `n := 0; n, VALUE = second(VALUE); fmt.Println(n)`},
	{"change places with a variable", `c := badge{"c", 3}; VALUE, c = c, VALUE; c.count++; fmt.Println(c.name, c.count)`},
	{"compare with a literal", `fmt.Println(VALUE == badge{"a", 1}, VALUE != badge{"a", 1})`},
	{"compare with a variable", `c := badge{"a", 1}; fmt.Println(VALUE == c, c != VALUE)`},
	{"compare pointers", `c := &badge{"a", 1}; fmt.Println(POINTER == c, POINTER == POINTER)`},
	{"test for nil", `fmt.Println(POINTER == nil, POINTER != nil)`},
	{"switch on text", `switch FIELD.name { case "a": fmt.Println("one"); case "b", "c": fmt.Println("two"); default: fmt.Println("none") }`},
	{"switch on a number", `switch FIELD.count { case 1: fmt.Println("one"); default: fmt.Println("more") }`},
	{"call a value method", `fmt.Println(FIELD.size())`},
	{"call a value method that changes its copy", `fmt.Println(FIELD.spend())`},
	{"call a changing method", `fmt.Println(FIELD.bump())`},
	{"call a reading method", `fmt.Println(FIELD.peek())`},
	{"call a changing method twice", `FIELD.bump(); FIELD.bump()`},
	{"call Clone", `c := FIELD.Clone(); c.count = 6; fmt.Println(c.name, c.count)`},
	{"call Borrow", `fmt.Println(FIELD.Borrow())`},
	{"call Into", `fmt.Println(FIELD.Into())`},
	{"call Eq", `fmt.Println(FIELD.Eq(POINTER))`},
	{"call Drop", `FIELD.Drop()`},
	{"call Default", `fmt.Println(FIELD.Default())`},
	{"pass the value", `fmt.Println(taken(VALUE))`},
	{"pass the pointer to read", `fmt.Println(look(POINTER), shout(POINTER))`},
	{"pass the pointer to change", `fmt.Println(grow(POINTER))`},
	{"pass both", `fmt.Println(both(VALUE, POINTER))`},
	{"get the value back", `c := give(VALUE); c.count = 6; fmt.Println(c.count)`},
	{"get the value back beside its text", `c, s := beside(VALUE); c.count += 6; fmt.Println(c.name, c.count, s)`},
	{"get the value back twice", `c, d := doubled(VALUE); c.count = 6; fmt.Println(c.name, c.count, d.name, d.count)`},
	{"get the value back from a switch on its text", `c := chosen(VALUE); c.count += 6; fmt.Println(c.name, c.count)`},
	{"get the value back or the program's own error", `c, err := sure(VALUE); if err != nil { fmt.Println(err); return }; c.count += 6; fmt.Println(c.name, c.count)`},
	{"get the program's own error after a change", `if err := held(POINTER); err != nil { fmt.Println(err) }; if err := held(POINTER); err != nil { fmt.Println(err.Error()) }`},
	{"get the pointer back", `c := keep(POINTER); c.count = 6; fmt.Println(c.name)`},
	{"put the value in a list", `l := []badge{VALUE}; l[0].count = 6; fmt.Println(l[0].name, l[0].count)`},
	{"put the pointer in a list", `l := []*badge{POINTER}; l[0].count = 6; fmt.Println(l[0].name)`},
	{"append the value", `var l []badge; l = append(l, VALUE); l[0].count = 6; fmt.Println(l[0].name, l[0].count)`},
	{"append the pointer", `var l []*badge; l = append(l, POINTER); l[0].count = 6; fmt.Println(l[0].name)`},
	{"put the value in a map", `m := map[string]badge{"k": VALUE}; fmt.Println(m["k"].count)`},
	{"put the value in a record", `s := box{VALUE, 1}; s.b.count = 6; fmt.Println(s.b.name, s.b.count)`},
	{"put the pointer in a record", `s := link{POINTER, 1}; s.b.count = 6; fmt.Println(s.b.name)`},
	{"loop up to a field", `for i := 0; i < FIELD.count; i++ { fmt.Println(i) }`},
	{"loop up to a field that the loop sets", `FIELD.count = 3; for i := 0; i < FIELD.count; i++ { fmt.Println(i); if i == 1 { FIELD.count = 2 } }`},
	{"loop up to a field of a record that the loop replaces", `FIELD.count = 3; for i := 0; i < FIELD.count; i++ { fmt.Println(i); if i == 1 { VALUE = badge{"z", 1} } }`},
	{"loop up to a field that a method changes", `FIELD.count = 3; for i := 0; i < FIELD.count; i++ { fmt.Println(i); if i == 1 { FIELD.Drop() } }`},
	{"loop up to a field through the pointer", `c := POINTER; c.count = 3; for i := 0; i < c.count; i++ { fmt.Println(i); if i == 1 { VALUE = badge{"z", 1} } }`},
	{"loop up to a field and set another", `FIELD.count = 3; for i := 0; i < FIELD.count; i++ { FIELD.name += "l"; fmt.Println(i, FIELD.name) }`},
	{"loop over a field's text", `for _, c := range FIELD.name { fmt.Println(c) }`},
	{"assign from a method that changes it", `FIELD.count = FIELD.bump() + 1`},
	{"assign from a call that changes it", `FIELD.count = grow(POINTER) + 1`},
	{"add a call that changes it", `FIELD.count += FIELD.bump()`},
	{"divide by a call that changes it", `FIELD.count /= FIELD.bump()`},
	{"join a call that changes it", `FIELD.name += FIELD.loud()`},
	{"append a call that changes it", `l := []int{}; l = append(l, FIELD.bump(), FIELD.count); fmt.Println(l[0], l[1])`},
	{"add to a map at a field that the call changes", `m := map[int]int{1: 1, 2: 2}; m[FIELD.count] += FIELD.bump(); fmt.Println(m[1], m[2])`},
	{"compare with a call that changes it", `fmt.Println(FIELD.count == FIELD.bump(), FIELD.name == FIELD.loud())`},
	{"replace from a call that changes it", `VALUE = badge{"r", grow(POINTER)}`},
	{"set a map at a field that the call changes", `m := map[string]int{}; m[FIELD.name] = FIELD.bump(); fmt.Println(m["a"], m["a!"])`},
	{"set a map at a number that the call changes", `m := map[int]int{}; m[FIELD.count] = FIELD.bump(); fmt.Println(m[1], m[2])`},
	{"set a list at a field that the call changes", `l := []int{0, 0, 0, 0}; l[FIELD.count] = FIELD.bump(); fmt.Println(l[0], l[1], l[2], l[3])`},
	{"set an array at a field that the call changes", `var l [4]int; l[FIELD.count] = FIELD.bump(); fmt.Println(l[0], l[1], l[2], l[3])`},
	{"set a list and a number together", `l := []int{0, 0, 0, 0}; n := 0; l[FIELD.count], n = 7, FIELD.bump(); fmt.Println(l[1], l[2], n)`},
	{"set two fields together", `FIELD.name, FIELD.count = "q", FIELD.bump()`},
	{"join text", `s := FIELD.name + "!"; fmt.Println(s)`},
	{"join text onto a field", `FIELD.name = FIELD.name + "x" + "!"`},
	{"print a field beside a change", `fmt.Println(FIELD.name, FIELD.count, FIELD.bump())`},
	{"print trimmed text beside a change", `fmt.Println(strings.TrimSpace(FIELD.name), FIELD.bump())`},
	{"pass trimmed text to a changing method", `FIELD.note(strings.TrimSpace(FIELD.name))`},
	{"pass trimmed text beside the pointer", `fmt.Println(words(strings.TrimSpace(FIELD.name), POINTER))`},
	{"pass a field beside the pointer", `fmt.Println(words(FIELD.name, POINTER))`},
	{"add a change to a field read first", `n := FIELD.count + FIELD.bump(); fmt.Println(n)`},
	{"switch on the value", `c := badge{"a", 1}; switch VALUE { case c: fmt.Println("same"); default: fmt.Println("other") }`},
	{"switch on the pointer", `c := &badge{"a", 1}; switch POINTER { case c: fmt.Println("same"); default: fmt.Println("other") }`},
	{"switch on the pointer, which is a case", `c := &badge{"a", 1}; switch c { case POINTER: fmt.Println("same"); case c: fmt.Println("itself") }`},
	{"switch on the pointer for nil", `switch POINTER { case nil: fmt.Println("nil"); default: fmt.Println("set") }`},
	{"case of a field's text", `want := "a"; switch want { case FIELD.name: fmt.Println("found"); default: fmt.Println("none") }`},
	{"case of a field's number", `switch 1 { case FIELD.count: fmt.Println("one"); default: fmt.Println("more") }`},
	{"set a field's text in an if's header", `if x := FIELD.name; x != "" { fmt.Println(x + "!", FIELD.bump(), x) }`},
	{"set the value in an if's header", `if x := VALUE; x.count > 0 { x.count += 3; fmt.Println(x.name, x.count) }`},
	{"set the pointer in an if's header", `if x := POINTER; x != nil { x.count += 3; fmt.Println(x.name, x.count) }`},
	{"pass the value and its text", `fmt.Println(spread(VALUE, FIELD.name, FIELD.count))`},
	{"test a field, then change it", `if FIELD.count > 0 && FIELD.bump() > 1 { fmt.Println(FIELD.name) }`},
}

var textParts = map[string]string{
	"kind":  "type kind string",
	"red":   "const red, blue = kind(\"red\"), kind(\"blue\")",
	"blue":  "const red, blue = kind(\"red\"), kind(\"blue\")",
	"bag":   "type bag struct {\n\tk kind\n\tn int\n}",
	"sack":  "type sack struct{ kinds []kind }",
	"text":  "func (k kind) text() string { return string(k) }",
	"short": "func (k kind) short() bool { return k == \"red\" }",
	"Into":  "func (k kind) Into() string { return \"into \" + string(k) }",
	"Clone": "func (k kind) Clone() string { return \"clone \" + string(k) }",
	"pass":  "func pass(k kind) kind { return k }",
	"plain": "func plain(s string) int { return len(s) }",
	"made":  "func made(s string) kind { return kind(s + \"d\") }",
}

func textHolders() []holder {
	var all []holder
	for _, from := range []struct{ name, value string }{{"fixed", `kind("red")`}, {"built", `made("re")`}} {
		v := from.value
		all = append(all,
			holder{from.name + " local", "func main() {\n\tk := " + v + "\n\tBODY\n\tfmt.Println(k.text())\n}", "", "k", ""},
			holder{from.name + " parameter", "func use(k kind) {\n\tBODY\n}\n\nfunc main() {\n\tk := " + v + "\n\tuse(k)\n\tfmt.Println(k.text())\n}", "", "k", ""},
			holder{from.name + " receiver", "func (k kind) use() {\n\tBODY\n}\n\nfunc main() {\n\tk := " + v + "\n\tk.use()\n\tfmt.Println(k.text())\n}", "", "k", ""},
			holder{from.name + " field", "func main() {\n\tb := bag{" + v + ", 1}\n\tBODY\n\tfmt.Println(b.k.text())\n}", "", "b.k", ""},
			holder{from.name + " field of a shared record", "func main() {\n\tb := &bag{" + v + ", 1}\n\tother := b\n\tother.k = \"blue\"\n\tBODY\n\tfmt.Println(b.k.text())\n}", "", "b.k", ""},
			holder{from.name + " list item", "func main() {\n\tall := []kind{" + v + ", \"blue\"}\n\tBODY\n\tfmt.Println(all[0].text())\n}", "", "all[0]", ""},
			holder{from.name + " array item", "func main() {\n\tall := [2]kind{" + v + ", \"blue\"}\n\tBODY\n\tfmt.Println(all[0].text())\n}", "", "all[0]", ""},
			holder{from.name + " in an if's header", "func main() {\n\tall := []kind{" + v + ", \"blue\"}\n\tif k := all[0]; k != \"\" {\n\t\tBODY\n\t}\n\tfmt.Println(all[0].text())\n}", "", "k", ""},
			holder{from.name + " loop value", "func main() {\n\tall := []kind{" + v + ", \"blue\"}\n\tfor _, k := range all {\n\t\tBODY\n\t}\n\tfmt.Println(all[0].text())\n}", "", "k", ""},
			holder{from.name + " item of a record's list", "func main() {\n\ts := sack{[]kind{" + v + "}}\n\tBODY\n\tfmt.Println(s.kinds[0].text())\n}", "", "s.kinds[0]", ""},
			holder{from.name + " map value", "func main() {\n\tall := map[string]kind{\"a\": " + v + "}\n\tBODY\n\tfmt.Println(all[\"a\"].text(), all[\"z\"].text())\n}", "", "all[\"a\"]", ""},
		)
	}
	return append(all, holder{"constant", "func main() {\n\tBODY\n\tfmt.Println(blue.text())\n}", "", "red", ""})
}

var textUses = []heldUse{
	readByte,
	{"switch", `switch VALUE { case red: fmt.Println(1); case blue: fmt.Println(2); default: fmt.Println(3) }`},
	{"switch with one case", `switch VALUE { case red: fmt.Println(1) }`},
	{"compare with a constant", `fmt.Println(VALUE == red, VALUE != blue, red == VALUE)`},
	{"compare with a literal", `if VALUE == "red" { fmt.Println("yes") }`},
	{"compare with empty text", `fmt.Println(VALUE == "", len(string(VALUE)))`},
	{"measure", `fmt.Println(len(VALUE))`},
	{"call a method", `fmt.Println(VALUE.text(), VALUE.short())`},
	{"call Into", `fmt.Println(VALUE.Into())`},
	{"call Clone", `fmt.Println(VALUE.Clone())`},
	{"print as text", `fmt.Println(string(VALUE))`},
	{"copy", `c := VALUE; c = "other"; fmt.Println(c.text())`},
	{"replace", `VALUE = "new"`},
	{"pass and return", `fmt.Println(pass(VALUE).text())`},
	{"pass as text", `fmt.Println(plain(string(VALUE)))`},
	{"trim", `fmt.Println(strings.TrimSpace(string(VALUE)))`},
	{"test its start", `fmt.Println(strings.HasPrefix("reds", string(VALUE)))`},
	{"join", `joined := string(VALUE) + "!"; fmt.Println(joined)`},
	{"use as a map key", `m := map[string]int{"red": 4}; fmt.Println(m[string(VALUE)])`},
	{"set a map at it", `m := map[string]int{}; m[string(VALUE)]++; fmt.Println(m["red"])`},
	{"put in a list", `l := []kind{VALUE, "x"}; l[1] = VALUE; fmt.Println(l[1].text())`},
	{"fill a made list", `l := make([]kind, 2); l[1] = VALUE; fmt.Println(l[0].text(), l[1].text())`},
	{"switch against a variable", `want := made("re"); switch VALUE { case want: fmt.Println(1); default: fmt.Println(2) }`},
	{"case of a switch", `want := made("re"); switch want { case VALUE: fmt.Println(1); default: fmt.Println(2) }`},
	{"compare arrays that hold it", `a := [2]kind{VALUE, "y"}; b := a; fmt.Println(a == b)`},
	{"compare arrays of records that hold it", `a := [2]bag{{VALUE, 1}}; b := a; b[1].n = 2; fmt.Println(a == b)`},
	{"compare records that hold it", `fmt.Println(bag{VALUE, 1} == bag{"red", 1})`},
}

var listParts = map[string]string{
	"named":   "func named(n int) string { if n > 2 { return \"c\" }; return \"b\" }",
	"shelf":   "type shelf struct{ all []string }",
	"count":   "func count(all []string) int { return len(all) }",
	"mark":    "func mark(all []string) { all[0] = \"m\" }",
	"same":    "func same(all []string) []string { return all }",
	"list":    "func list() []string { return []string{\"a\", \"b\"} }",
	"counted": "func counted(all *[]string) int { n := 0; for _, s := range *all { n += len(s) }; return n + len(*all) }",
	"grown":   "func grown(all *[]string) int { *all = append(*all, \"g\"); return len(*all) }",
	"renewed": "func renewed(all *[]string) { *all = []string{\"r\"} }",
	"ignored": "func ignored(all *[]string) int { return 4 }",
	"onward":  "func onward(all *[]string) int { return grown(all) + counted(all) + count(*all) }",
	"both":    "func both(a, b *[]string) { *a = append(*a, (*b)[0]) }",
	"beside":  "func beside(all *[]string, same []string) int { *all = append(*all, \"q\"); return len(same) }",
	"written": "func written(all *[]string, same []string) string { (*all)[0] = \"w\"; return same[0] }",
	"matched": "func matched(all *[]string, same []string) bool { return len(*all) == len(same) }",
	"at":      "func at(all *[]string, n int, s string) { (*all)[n] = s }",
	"accent":  "func accent(all *[]string) { *all = append(*all, \"é\") }",
	"upper":   "func upper(s string) string { return strings.ToUpper(s) }",
}

var listHolders = []holder{
	{"list local", "func main() {\n\tall := []string{\"a\", \"b\"}\n\tBODY\n\tfmt.Println(len(all), all[0])\n}", "", "all", ""},
	{"list from a call", "func main() {\n\tall := list()\n\tBODY\n\tfmt.Println(len(all), all[0])\n}", "", "all", ""},
	{"list parameter", "func use(all []string) {\n\tBODY\n}\n\nfunc main() {\n\tall := []string{\"a\", \"b\"}\n\tuse(all)\n\tfmt.Println(len(all), all[0])\n}", "", "all", ""},
	{"list field", "func main() {\n\th := shelf{[]string{\"a\", \"b\"}}\n\tBODY\n\tfmt.Println(len(h.all), h.all[0])\n}", "", "h.all", ""},
	{"list field of a receiver", "func (h *shelf) use() {\n\tBODY\n}\n\nfunc main() {\n\th := shelf{[]string{\"a\", \"b\"}}\n\th.use()\n\tfmt.Println(len(h.all), h.all[0])\n}", "", "h.all", ""},
	{"list field of a shared record", "func main() {\n\th := &shelf{[]string{\"a\", \"b\"}}\n\tother := h\n\tBODY\n\tfmt.Println(len(h.all), other.all[0])\n}", "", "h.all", ""},
	{"row", "func main() {\n\trows := [][]string{{\"a\", \"b\"}}\n\tBODY\n\tfmt.Println(len(rows[0]), rows[0][0])\n}", "", "rows[0]", ""},
	{"loop row", "func main() {\n\trows := [][]string{{\"a\", \"b\"}}\n\tfor _, row := range rows {\n\t\tBODY\n\t}\n\tfmt.Println(len(rows[0]), rows[0][0])\n}", "", "row", ""},
	{"list in a map", "func main() {\n\tall := map[string][]string{\"k\": {\"a\", \"b\"}}\n\tBODY\n\tfmt.Println(len(all[\"k\"]), all[\"k\"][0])\n}", "", "all[\"k\"]", ""},
	{"array", "func main() {\n\tall := [2]string{\"a\", \"b\"}\n\tBODY\n\tfmt.Println(len(all), all[0])\n}", "", "all", ""},
	{"list behind a pointer", "func use(all *[]string) {\n\tBODY\n}\n\nfunc main() {\n\tall := []string{\"a\", \"b\"}\n\tuse(&all)\n\tfmt.Println(len(all), all[0])\n}", "", "(*all)", ""},
	{"list field behind a pointer", "func use(all *[]string) {\n\tBODY\n}\n\nfunc main() {\n\th := shelf{[]string{\"a\", \"b\"}}\n\tuse(&h.all)\n\tfmt.Println(len(h.all), h.all[0])\n}", "", "(*all)", ""},
	{"row behind a pointer", "func use(rows *[][]string) {\n\tBODY\n}\n\nfunc main() {\n\trows := [][]string{{\"a\", \"b\"}}\n\tuse(&rows)\n\tfmt.Println(len(rows[0]), rows[0][0])\n}", "", "(*rows)[0]", ""},
}

var mapParts = map[string]string{
	"named":   "func named(n int) string { if n > 2 { return \"c\" }; return \"b\" }",
	"shelf":   "type shelf struct{ all map[string]int }",
	"count":   "func count(all map[string]int) int { return len(all) }",
	"mark":    "func mark(all map[string]int) { all[\"a\"] = 9 }",
	"same":    "func same(all map[string]int) map[string]int { return all }",
	"table":   "func table() map[string]int { return map[string]int{\"a\": 1, \"b\": 2} }",
	"counted": "func counted(all *map[string]int) int { return len(*all) + (*all)[\"a\"] }",
	"grown":   "func grown(all *map[string]int) int { (*all)[\"g\"] = len(*all); return len(*all) }",
	"renewed": "func renewed(all *map[string]int) { *all = map[string]int{\"a\": 7} }",
	"beside":  "func beside(all *map[string]int, same map[string]int) int { (*all)[\"q\"] = 1; return len(same) }",
	"both":    "func both(a, b *map[string]int) { (*a)[\"b\"] = (*b)[\"a\"] }",
	"ignored": "func ignored(all *map[string]int) int { return 4 }",
	"onward":  "func onward(all *map[string]int) int { return grown(all) + counted(all) }",
}

var mapHolders = []holder{
	{"map local", "func main() {\n\tall := map[string]int{\"a\": 1, \"b\": 2}\n\tBODY\n\tfmt.Println(len(all), all[\"a\"])\n}", "", "all", ""},
	{"map from a call", "func main() {\n\tall := table()\n\tBODY\n\tfmt.Println(len(all), all[\"a\"])\n}", "", "all", ""},
	{"map returned after filling", "func filled() map[string]int {\n\tall := make(map[string]int)\n\tBODY\n\treturn all\n}\n\nfunc main() {\n\tall := filled()\n\tfmt.Println(len(all), all[\"a\"])\n}", "", "all", ""},
	{"map parameter", "func use(all map[string]int) {\n\tBODY\n}\n\nfunc main() {\n\tall := map[string]int{\"a\": 1, \"b\": 2}\n\tuse(all)\n\tfmt.Println(len(all), all[\"a\"])\n}", "", "all", ""},
	{"map behind a pointer", "func use(all *map[string]int) {\n\tBODY\n}\n\nfunc main() {\n\tall := map[string]int{\"a\": 1, \"b\": 2}\n\tuse(&all)\n\tfmt.Println(len(all), all[\"a\"])\n}", "", "(*all)", ""},
	{"map in a record", "func main() {\n\th := shelf{map[string]int{\"a\": 1, \"b\": 2}}\n\tBODY\n\tfmt.Println(len(h.all), h.all[\"a\"])\n}", "", "h.all", ""},
}

var mapUses = []heldUse{
	{"read", `fmt.Println(VALUE["a"], VALUE["none"], len(VALUE))`},
	{"read and test", `if n, ok := VALUE["a"]; ok { fmt.Println(n) }; _, ok := VALUE["none"]; fmt.Println(ok)`},
	{"set", `VALUE["c"] = 3; fmt.Println(VALUE["c"])`},
	{"add to an item", `VALUE["a"]++; VALUE["z"] += 2; fmt.Println(VALUE["a"], VALUE["z"])`},
	{"set from another item", `VALUE["a"] = VALUE["b"] + 5`},
	{"set at its own length", `VALUE[named(len(VALUE))] = len(VALUE); fmt.Println(VALUE["b"], VALUE["c"])`},
	{"delete", `delete(VALUE, "a"); delete(VALUE, "none"); fmt.Println(len(VALUE))`},
	{"total", `n := 0; for _, x := range VALUE { n += x }; fmt.Println(n)`},
	{"weigh", `n := 0; for k, x := range VALUE { n += len(k) * x }; fmt.Println(n)`},
	{"change, then weigh", `VALUE["c"] = 3; n := 0; for k, x := range VALUE { n += len(k) * x }; fmt.Println(n)`},
	{"loop over and change", `for k := range VALUE { VALUE[k] = 5 }; fmt.Println(VALUE["a"])`},
	{"pass to read", `fmt.Println(count(VALUE))`},
	{"pass to change", `mark(VALUE)`},
	{"pass and return", `fmt.Println(len(same(VALUE)))`},
	{"share", `c := VALUE; c["q"] = 1; fmt.Println(len(c), len(VALUE))`},
	{"test for nil", `fmt.Println(VALUE == nil)`},
	{"set to nil", `VALUE = nil; fmt.Println(len(VALUE))`},
	{"set to another", `VALUE = table(); fmt.Println(VALUE["b"])`},
	{"lend to read", `fmt.Println(counted(&VALUE), ignored(&VALUE))`},
	{"lend to change", `fmt.Println(grown(&VALUE)); fmt.Println(VALUE["g"])`},
	{"lend to replace", `renewed(&VALUE); fmt.Println(len(VALUE))`},
	{"lend onward", `fmt.Println(onward(&VALUE))`},
	{"lend twice at once", `both(&VALUE, &VALUE); fmt.Println(VALUE["b"])`},
	{"lend nothing", `fmt.Println(ignored(nil))`},
	{"lend nothing and read it", `fmt.Println(counted(nil))`},
	{"lend inside a closure", `f := func() int { return grown(&VALUE) }; fmt.Println(f(), len(VALUE))`},
	{"lend to a deferred call", `defer grown(&VALUE); fmt.Println(len(VALUE))`},
	{"lend beside itself", `fmt.Println(beside(&VALUE, VALUE), len(VALUE))`},
	{"lend beside a read", `fmt.Println(VALUE["g"], grown(&VALUE), VALUE["g"])`},
	{"set from a call it is lent to", `VALUE["x"] = grown(&VALUE); fmt.Println(VALUE["x"], len(VALUE))`},
	{"add from a call it is lent to", `VALUE["g"] += grown(&VALUE); fmt.Println(VALUE["g"])`},
	{"lend inside its own loop", `for range VALUE { grown(&VALUE) }; fmt.Println(len(VALUE))`},
	{"keep its address", `p := &VALUE; (*p)["y"] = 1; fmt.Println(len(VALUE))`},
}

var listUses = []heldUse{
	{"case of a loop's switch", `want := "b"; for _, x := range VALUE { switch want { case x: fmt.Println("found", x) } }`},
	{"switch of a loop", `want := "b"; for _, x := range VALUE { switch x { case want: fmt.Println("found", x); default: fmt.Println("none") } }`},
	{"loop over", `for i, x := range VALUE { fmt.Println(i, x) }`},
	{"loop over and change the item", `for _, x := range VALUE { x += "!"; fmt.Println(x) }`},
	{"loop over and change the list", `for i, x := range VALUE { VALUE[1] = "n"; fmt.Println(i, x) }`},
	{"read", `fmt.Println(VALUE[0], VALUE[len(VALUE)-1])`},
	{"set an item", `VALUE[1] = "c"; fmt.Println(VALUE[1])`},
	{"join onto an item", `VALUE[1] += "c"; fmt.Println(VALUE[1])`},
	{"join two items", `VALUE[0] = VALUE[1] + VALUE[0]`},
	{"swap two items", `VALUE[0], VALUE[1] = VALUE[1], VALUE[0]`},
	{"append", `VALUE = append(VALUE, "z"); fmt.Println(VALUE[2])`},
	{"append its own item", `VALUE = append(VALUE, VALUE[0]); fmt.Println(VALUE[2])`},
	{"pass to read", `fmt.Println(count(VALUE))`},
	{"pass to change", `mark(VALUE)`},
	{"pass and return", `fmt.Println(len(same(VALUE)))`},
	{"share", `c := VALUE; c[0] = "q"; fmt.Println(len(c))`},
	{"join with a separator", `fmt.Println(strings.Join(VALUE, "-"))`},
	{"join from the second item", `fmt.Println(strings.Join(VALUE[1:], "-"))`},
	{"join around an item", `fmt.Println(strings.Join(VALUE, VALUE[0]))`},
	{"join, then change", `joined := strings.Join(VALUE, "-"); VALUE[0] = "j"; fmt.Println(joined, VALUE[0])`},
	{"test for nil", `fmt.Println(VALUE == nil)`},
	{"set to nil", `VALUE = nil; fmt.Println(len(VALUE))`},
	{"put in a record", `s := shelf{VALUE}; fmt.Println(s.all[0])`},
	{"put in a list", `l := [][]string{VALUE}; fmt.Println(l[0][1])`},
	{"copy an item, then change it", `x := VALUE[0]; VALUE[0] = "w"; fmt.Println(x)`},
	{"compare an item", `fmt.Println(VALUE[0] == "a", VALUE[0] != VALUE[1])`},
	{"switch on an item", `switch VALUE[1] { case "b": fmt.Println("yes"); default: fmt.Println("no") }`},
	{"lend to read", `fmt.Println(counted(&VALUE), ignored(&VALUE))`},
	{"lend to change", `fmt.Println(grown(&VALUE)); fmt.Println(VALUE[len(VALUE)-1])`},
	{"lend to replace", `renewed(&VALUE); fmt.Println(VALUE[0])`},
	{"lend onward", `fmt.Println(onward(&VALUE))`},
	{"lend twice at once", `both(&VALUE, &VALUE); fmt.Println(len(VALUE))`},
	{"lend nothing", `fmt.Println(ignored(nil))`},
	{"lend nothing and read it", `fmt.Println(counted(nil))`},
	{"lend inside a closure", `f := func() int { return grown(&VALUE) }; fmt.Println(f(), len(VALUE))`},
	{"lend to a deferred call", `defer grown(&VALUE); fmt.Println(len(VALUE))`},
	{"lend beside itself", `fmt.Println(beside(&VALUE, VALUE), len(VALUE))`},
	{"lend to write beside itself", `fmt.Println(written(&VALUE, VALUE), VALUE[0])`},
	{"lend to read beside itself", `fmt.Println(matched(&VALUE, VALUE))`},
	{"lend with its own length and item", `at(&VALUE, len(VALUE)-1, VALUE[0]); fmt.Println(VALUE[1])`},
	{"lend beside a read", `fmt.Println(len(VALUE), grown(&VALUE), len(VALUE))`},
	{"lend inside its own loop", `for i, x := range VALUE { fmt.Println(i, x, grown(&VALUE)) }`},
	{"set an item from a call it is lent to", `VALUE[len(VALUE)-1] = named(grown(&VALUE)); fmt.Println(VALUE[1], VALUE[2])`},
	{"append what a call it is lent to returns", `VALUE = append(VALUE, named(grown(&VALUE))); fmt.Println(len(VALUE))`},
	{"write its items in upper case", `for _, x := range VALUE { fmt.Println(strings.ToUpper(x)) }`},
	{"write its items in upper case after a call adds an accent", `accent(&VALUE); for _, x := range VALUE { fmt.Println(strings.ToUpper(x)) }`},
	{"write its items in upper case by a call after an accent is set", `VALUE[1] = "é"; for _, x := range VALUE { fmt.Println(upper(x)) }`},
	{"take off the last item", `VALUE = VALUE[:len(VALUE)-1]; fmt.Println(len(VALUE))`},
	{"keep its address", `p := &VALUE; *p = append(*p, "y"); fmt.Println(len(VALUE))`},
}

type filling struct {
	name, made, one, two, show string
}

var fillings = []filling{
	{"int", "int", "1", "2", "v"},
	{"small number", "uint8", "200", "100", "v"},
	{"big number", "int", "9223372036854775807", "1", "v"},
	{"fraction", "float64", "1.5", "2.25", "v > 2"},
	{"boolean", "bool", "true", "false", "v"},
	{"text", "string", `"a"`, `"b"`, "v"},
	{"text type", "kind", `"a"`, `"b"`, "string(v)"},
	{"record", "spot", "spot{1, 2}", "spot{x: 3}", "v.x"},
	{"record with text", "tag", `tag{"a", 1}`, `tag{n: 2}`, "v.s, v.n"},
	{"record with a pointer", "room", "room{&spot{1, 2}}", "room{}", "v.at == nil"},
	{"record with a list", "bag", `bag{[]string{"a"}}`, "bag{}", "len(v.all)"},
	{"pointer", "*spot", "&spot{1, 2}", "&spot{3, 4}", "v.x"},
	{"list", "[]int", "[]int{1}", "[]int{2, 3}", "len(v)"},
	{"array", "[2]int", "[2]int{1, 2}", "[2]int{3}", "v[0]"},
	{"long array", "[40]int", "[40]int{1, 2}", "[40]int{3}", "v[0]"},
	{"empty record", "none", "none{}", "none{}", "v == none{}"},
	{"generic record", "pair[int, string]", `pair[int, string]{1, "a"}`, `pair[int, string]{b: "b"}`, "v.a, v.b"},
}

var genericParts = map[string]string{
	"kind":    "type kind string\n\nfunc (k kind) loud() string { return string(k) }",
	"spot":    "type spot struct{ x, y int }",
	"tag":     "type tag struct {\n\ts string\n\tn int\n}",
	"room":    "type room struct{ at *spot }",
	"bag":     "type bag struct{ all []string }",
	"none":    "type none struct{}",
	"pair":    "type pair[A, B any] struct {\n\ta A\n\tb B\n}",
	"turned":  "func turned[A, B any](p pair[A, B]) pair[B, A] { return pair[B, A]{p.b, p.a} }",
	"pile":    "type pile[T any] struct {\n\tall []T\n\ttop T\n}\n\nfunc newPile[T any]() *pile[T] { return &pile[T]{all: make([]T, 0)} }\n\nfunc (p *pile[T]) put(x T) { p.all = append(p.all, x); p.top = x }\n\nfunc (p *pile[E]) take() (E, bool) {\n\tvar none E\n\tif len(p.all) == 0 {\n\t\treturn none, false\n\t}\n\tx := p.all[len(p.all)-1]\n\tp.all = p.all[:len(p.all)-1]\n\treturn x, true\n}\n\nfunc (p *pile[T]) size() int { return len(p.all) }",
	"newPile": "type pile[T any] struct {\n\tall []T\n\ttop T\n}\n\nfunc newPile[T any]() *pile[T] { return &pile[T]{all: make([]T, 0)} }\n\nfunc (p *pile[T]) put(x T) { p.all = append(p.all, x); p.top = x }\n\nfunc (p *pile[E]) take() (E, bool) {\n\tvar none E\n\tif len(p.all) == 0 {\n\t\treturn none, false\n\t}\n\tx := p.all[len(p.all)-1]\n\tp.all = p.all[:len(p.all)-1]\n\treturn x, true\n}\n\nfunc (p *pile[T]) size() int { return len(p.all) }",
	"fill":    "func fill[T any](p *pile[T], x T) { p.put(x); p.put(p.top) }",
	"itself":  "func itself[T any](x T) T { return x }",
	"twice":   "func twice[T any](x T) (T, T) { return itself(x), itself[T](x) }",
	"last":    "func last[T any](all []T) T { return all[len(all)-1] }",
	"filled":  "func filled[T any](x T, n int) []T {\n\tall := make([]T, n)\n\tfor i := range all {\n\t\tif i > 0 {\n\t\t\tall[i] = x\n\t\t}\n\t}\n\treturn all\n}",
	"same":    "func same[T comparable](a, b T) bool { return a == b }",
	"find":    "func find[T comparable](all []T, x T) int {\n\tfor i, v := range all {\n\t\tif v == x {\n\t\t\treturn i\n\t\t}\n\t}\n\treturn -1\n}",
	"kept":    "type kept[T any] struct {\n\tv    T\n\tnext *kept[T]\n}",
	"shelf":   "type shelf[T any] struct{ all []T }\n\nfunc (s *shelf[T]) push(x *T) { s.all = append(s.all, *x) }\n\nfunc (s *shelf[E]) pop() (*E, bool) {\n\tvar x E\n\tif len(s.all) == 0 {\n\t\treturn &x, false\n\t}\n\tx = s.all[len(s.all)-1]\n\ts.all = s.all[:len(s.all)-1]\n\treturn &x, true\n}",
	"first":   "func first[T any](all []T) *T {\n\tif len(all) == 0 {\n\t\treturn nil\n\t}\n\tx := all[0]\n\treturn &x\n}",
	"read":    "func read[T any](p *T) T { return *p }",
	"through": "func through[T any](p *T) *T { return p }",
	"set":     "func set[T any](p *T, x T) { *p = x }",
	"swap":    "func swap[T any](p *pair[T, T]) { p.a, p.b = p.b, p.a }",
}

var genericUses = []heldUse{
	{"put and take", `p := newPile[ARG](); p.put(ONE); p.put(TWO); v, ok := p.take(); fmt.Println(ok, p.size(), SHOW)`},
	{"take from nothing", `p := newPile[ARG](); v, ok := p.take(); fmt.Println(ok, SHOW)`},
	{"zero record", `p := pile[ARG]{}; p.put(ONE); v := p.top; fmt.Println(len(p.all), SHOW)`},
	{"zero value", `var p pile[ARG]; v := p.top; fmt.Println(SHOW)`},
	{"lend", `p := newPile[ARG](); fill(p, ONE); v := p.all[1]; fmt.Println(p.size(), SHOW)`},
	{"lend a local", `p := pile[ARG]{}; fill(&p, TWO); v := p.all[1]; fmt.Println(p.size(), SHOW)`},
	{"share", `p := newPile[ARG](); q := p; q.put(ONE); v := p.top; fmt.Println(p.size(), SHOW)`},
	{"copy a record", `p := pair[ARG, int]{ONE, 5}; q := p; q.a = TWO; v := p.a; fmt.Println(q.b, SHOW)`},
	{"pass through", `v := itself(ONE); fmt.Println(SHOW)`},
	{"pass through twice", `v, w := twice(ONE); fmt.Println(SHOW); v = w; fmt.Println(SHOW)`},
	{"pass a local", `x := ONE; var y ARG = x; v := itself(y); fmt.Println(SHOW)`},
	{"turn a record", `p := turned(pair[ARG, int]{ONE, 7}); v := p.b; fmt.Println(p.a, SHOW)`},
	{"turn a keyed record", `p := turned(pair[int, ARG]{b: TWO}); v := p.a; fmt.Println(p.b, SHOW)`},
	{"last of a list", `v := last([]ARG{ONE, TWO}); fmt.Println(SHOW)`},
	{"last of a local list", `all := []ARG{ONE, TWO}; v := last(all); fmt.Println(len(all), SHOW)`},
	{"fill a list", `for _, v := range filled[ARG](ONE, 3) { fmt.Println(SHOW) }`},
	{"compare", `fmt.Println(same[ARG](ONE, ONE), same[ARG](ONE, TWO))`},
	{"find", `fmt.Println(find([]ARG{ONE, TWO}, TWO), find([]ARG{ONE}, TWO))`},
	{"swap in place", `p := pair[ARG, ARG]{ONE, TWO}; swap(&p); v := p.a; fmt.Println(SHOW)`},
	{"chain", `k := &kept[ARG]{v: ONE}; k = &kept[ARG]{TWO, k}; v := k.next.v; fmt.Println(k.next.next == nil, SHOW)`},
	{"wrap around", `v := itself(ONE); w := v; fmt.Println(SHOW); v = w; fmt.Println(SHOW)`},
	{"nested", `p := newPile[pair[ARG, string]](); p.put(pair[ARG, string]{ONE, "k"}); v := p.top.a; fmt.Println(p.top.b, SHOW)`},
	{"change the copy", `p := newPile[ARG](); x := ONE; p.put(x); x = TWO; v := p.top; fmt.Println(SHOW); v = x; fmt.Println(SHOW)`},
	{"print", `fmt.Println(itself(ONE))`},
	{"push and pop by address", `s := &shelf[ARG]{}; x := ONE; s.push(&x); p, ok := s.pop(); v := *p; fmt.Println(ok, len(s.all), SHOW)`},
	{"pop by address from nothing", `s := shelf[ARG]{}; p, ok := s.pop(); v := *p; fmt.Println(ok, SHOW)`},
	{"push by address and change it", `s := &shelf[ARG]{}; x := ONE; s.push(&x); x = TWO; p, _ := s.pop(); v := *p; fmt.Println(SHOW); v = x; fmt.Println(SHOW)`},
	{"replace what was popped", `s := &shelf[ARG]{}; x := ONE; s.push(&x); s.push(&x); p, _ := s.pop(); q := p; *q = TWO; v := *p; fmt.Println(SHOW); p, _ = s.pop(); v = *p; fmt.Println(SHOW); v = *q; fmt.Println(SHOW)`},
	{"push what was popped", `s, r := &shelf[ARG]{}, &shelf[ARG]{}; x := ONE; s.push(&x); p, _ := s.pop(); r.push(p); *p = TWO; q, _ := r.pop(); v := *q; fmt.Println(len(s.all), SHOW)`},
	{"first by address", `p := first([]ARG{ONE, TWO}); v := *p; fmt.Println(p == nil, SHOW)`},
	{"first by address of nothing", `p := first([]ARG{}); fmt.Println(p == nil, first([]ARG{ONE}) != nil)`},
	{"read through an address", `x := TWO; v := read(&x); fmt.Println(SHOW)`},
	{"pass an address through", `x := ONE; p := through(&x); *p = TWO; v := x; fmt.Println(p == &x, SHOW)`},
	{"pass an address through and read it", `x := ONE; v := read(through(&x)); x = TWO; fmt.Println(SHOW); v = x; fmt.Println(SHOW)`},
	{"set through an address", `x := ONE; set(&x, TWO); v := x; fmt.Println(SHOW)`},
}

var toldPrograms = map[string]string{
	"show named rows": `type Lamps [][]bool
func (l Lamps) String() string{return "lamp"}
func main(){var l Lamps;fmt.Print(l)}`,
	"split and read characters": `func main(){
    file,err:=os.Open("rough.txt")
    if err!=nil{return}
    defer file.Close()
    lines:=bufio.NewScanner(file)
    for lines.Scan(){
        parts:=strings.Split(lines.Text(),";")
        for _,part:=range parts{fmt.Println(len(part));for _,c:=range part{fmt.Println(c)}}
    }
}`,
	"input as text": `func size(s string) int{return len(s)}
func main(){data,err:=io.ReadAll(os.Stdin);if err!=nil{return};fmt.Println(size(string(data)),size("λ"))}`,
	"read all input": `func main(){data,err:=io.ReadAll(os.Stdin);if err!=nil{fmt.Printf("%s",err);return};fmt.Println(len(data))}`,
	"fresh rows": `type Lights [][]bool
func (l Lights) Change(i int) {l[i][0]=true}
func main(){
    a:=make(Lights,2)
    for i:=range a {a[i]=make([]bool,1)}
    var b Lights
    for range 2 {var r []bool;r=append(r,false);b=append(b,r)}
    a.Change(1)
    b.Change(0)
    fmt.Println(a[0][0],a[1][0],b[0][0],b[1][0])
}`,
	"named rows": `type Lamps [][]bool
func (l Lamps) Size() int {return len(l)}
func (l Lamps) Change(i int) {l[i][0]=true}
func (l Lamps) Empty() Lamps {var other Lamps;return other}
func main(){l:=make(Lamps,2);fmt.Println(l.Size());l=l.Empty();fmt.Println(l.Size())}`,
	"arithmetic and comparisons": `func check(a, b, c int) {
    fmt.Println(a+b*c, (a+b)*c, a-(b-c), a+b+c, (a+b)%c, -a*b, a+b<c, a<b && (b<c || c<a), (a==b)==(b==c))
}
func main() { check(1, 2, 3); check(4, -2, -3) }`,
	"step after a nested continue": `func main() {
    n := 0
outer:
    for i:=0; i<3; i++ {
        for j:=0; j<2; j++ {
            n++
            if i == 1 { continue outer }
        }
    }
    fmt.Println(n)
}`,
	"network from an address": `import "net"
func main() { _, n, err := net.ParseCIDR("::ffff:192.0.2.65/120"); if err != nil { return }; fmt.Println(n.String(), n.Mask.String(), n.Contains(n.IP)) }`,
	"integer as text":       `func main() { for i := range []string{"a", "b"} { fmt.Printf("%s\n", i) } }`,
	"input lines in a list": `func main() { file, err := os.Open("rough.txt"); if err != nil { return }; defer file.Close(); lines := bufio.NewScanner(file); var all []string; for lines.Scan() { all = append(all, lines.Text()) }; for _, line := range all { fmt.Println(line) } }`,
	"lists returned in reverse": `func pair() ([]int, []int) { var a []int; b := []int{1}; return a, b }
func reverse() ([]int, []int) { a, b := pair(); return b, a }
func main() { a, b := reverse(); fmt.Println(len(a), len(b)) }`,
	"call in a returned pair": `func pair() ([]int, []int) { var a []int; b := []int{1}; return a, b }
func size(a []int) int { fmt.Println("called"); return len(a) }
func sizes() (int, int) { a, b := pair(); return len(a), size(b) }
func main() { a, b := sizes(); fmt.Println(a, b) }`,
	"independent lists": `func pair() ([]int, []int) { a := []int{1}; b := []int{2}; return a, b }
func main() { a, b := pair(); a[0] = 7; fmt.Println(a[0], b[0]) }`,
	"the same list twice": `func pair() ([]int, []int) { a := []int{1}; return a, a }
func main() { a, b := pair(); a[0] = 7; fmt.Println(a[0], b[0]) }`,
	"index before assignment": `func index(i int) int { fmt.Println("index");return i }
func rhs() int { fmt.Println("rhs");return 2 }
func main() { s:=[]int{7}; s[index(0)]=rhs(); s[index(0)]+=rhs(); fmt.Println(s[0]) }`,
	"map index before assignment": `func index(i int) int { fmt.Println("index");return i }
func rhs() int { fmt.Println("rhs");return 2 }
func main() { s:=map[int]int{}; s[index(0)]=rhs(); fmt.Println(s[0]) }`,
	"field index before assignment": `type item struct{ n int }
func index(i int) int { fmt.Println("index");return i }
func rhs() int { fmt.Println("rhs");return 2 }
func main() { s:=[]item{{7}}; s[index(0)].n=rhs(); fmt.Println(s[0].n) }`,
	"a file name changed by the data": `type page struct{ name string }

func (p *page) rename() string { p.name = "after"; return "saved" }

func main() {
    p := page{"before"}
    if err := os.WriteFile(p.name, []byte(p.rename()), 0600); err != nil { fmt.Println(err) }
    for _, name := range []string{"before", "after"} {
        if err := os.Remove(name); err != nil { fmt.Println(err) }
    }
}`,
	"the lines of a file":                    "func size() {\n\tfile, err := os.Open(\"lines.txt\")\n\tif err != nil {\n\t\tfmt.Println(err)\n\t\treturn\n\t}\n\tdefer file.Close()\n\ttotal := 0\n\tlines := bufio.NewScanner(file)\n\tfor lines.Scan() {\n\t\ttotal += len(lines.Text()) + 1\n\t}\n\tfmt.Println(total)\n}\n\nfunc main() {\n\tsize()\n}",
	"a switch on an error for nil":           "import \"strconv\"\n\nfunc main() {\n\tfor _, s := range []string{\"1\", \"x\"} {\n\t\t_, err := strconv.Atoi(s)\n\t\tswitch err {\n\t\tcase nil:\n\t\t\tfmt.Println(\"fine\")\n\t\tdefault:\n\t\t\tfmt.Println(\"bad\")\n\t\t}\n\t}\n}",
	"a switch on the program's own error":    "type failure string\n\nfunc (f failure) Error() string { return string(f) }\n\nconst far = failure(\"far\")\n\nfunc try(n int) error {\n\tif n > 1 {\n\t\treturn far\n\t}\n\treturn nil\n}\n\nfunc main() {\n\tfor n := range 3 {\n\t\tswitch try(n) {\n\t\tcase nil:\n\t\t\tfmt.Println(\"fine\")\n\t\tcase far:\n\t\t\tfmt.Println(\"far\")\n\t\t}\n\t}\n}",
	"a switch on records with pointers":      "type badge struct{ count int }\ntype link struct {\n\tb *badge\n\tn int\n}\n\nfunc main() {\n\tp := &badge{1}\n\ta, b := link{p, 1}, link{p, 1}\n\tswitch a {\n\tcase b:\n\t\tfmt.Println(\"equal\")\n\t}\n}",
	"a pointer field named crate":            "type badge struct{ count int }\ntype wagon struct{ crate *badge }\n\nfunc main() {\n\tp := &badge{1}\n\tw := wagon{p}\n\tp.count++\n\tif w.crate != nil {\n\t\tfmt.Println(w.crate.count)\n\t}\n}",
	"a type named Crate that links":          "type Crate struct {\n\tn    int\n\tnext *Crate\n}\n\nfunc main() {\n\tc := &Crate{n: 1}\n\tc = &Crate{2, c}\n\tfmt.Println(c.next.n)\n}",
	"a number field named drop":              "type foe struct{ drop, clone int }\n\nfunc main() {\n\ta := &foe{1, 2}\n\tb := a\n\tb.drop = 5\n\tb.clone++\n\tfmt.Println(a.drop, a.clone)\n}",
	"a case that is fallen into, both ways":  "type badge struct {\n\tname  string\n\tcount int\n}\n\nfunc (b *badge) bump() int { b.count++; b.name += \"!\"; return b.count }\n\nfunc main() {\n\tfor n := range 4 {\n\t\tb := badge{\"a\", 1}\n\t\tm := map[string]int{}\n\t\tswitch n {\n\t\tcase 1:\n\t\t\tfmt.Println(\"one\")\n\t\t\tfallthrough\n\t\tcase 2:\n\t\t\tm[b.name] = b.bump()\n\t\t\tfallthrough\n\t\tdefault:\n\t\t\tm[b.name] += b.bump()\n\t\t}\n\t\tfmt.Println(n, m[\"a\"], m[\"a!\"], m[\"a!!\"])\n\t}\n}",
	"zero records in an array literal":       "type badge struct{ count int }\ntype holder struct{ b *badge }\n\nfunc main() {\n\tp := &badge{1}\n\ths := [3]holder{{p}}\n\tfmt.Println(hs[1].b == hs[2].b, hs[0].b.count)\n}",
	"zero records in a keyed list":           "type badge struct{ count int }\ntype holder struct{ b *badge }\n\nfunc main() {\n\tp := &badge{1}\n\ths := []holder{2: {p}}\n\tfmt.Println(hs[0].b == hs[1].b, hs[2].b.count)\n}",
	"a zero pointer in an array is used":     "type badge struct{ count int }\ntype holder struct{ b *badge }\n\nfunc main() {\n\tp := &badge{1}\n\ths := [3]holder{{p}}\n\tfmt.Println(hs[1].b.count)\n}",
	"zero linked records in an array":        "type node struct {\n\tn    int\n\tnext *node\n}\n\nfunc main() {\n\tall := [2]node{}\n\tall[0].next = &node{n: 3}\n\tfmt.Println(all[0].next.n, all[1].n)\n}",
	"a store finds its record after":         "type badge struct{ count int }\ntype room struct{ b *badge }\n\nfunc swap(r *room) int { r.b = &badge{}; return 7 }\n\nfunc main() {\n\tx := &room{&badge{}}\n\ty := x\n\told := x.b\n\ty.b.count = swap(x)\n\tfmt.Println(old.count, x.b.count)\n}",
	"a store through nil runs its value":     "type badge struct{ count int }\n\nfunc next() int { fmt.Println(\"next\"); return 1 }\n\nfunc find(n int) *badge { if n > 0 { return &badge{} }; return nil }\n\nfunc main() {\n\tb := find(0)\n\tb.count = next()\n}",
	"a field's record set from its owner":    "type badge struct{ count int }\ntype game struct {\n\tcur *badge\n\tn   int\n}\n\nfunc (g *game) next() int { g.n++; return g.n }\n\nfunc (g *game) play() { g.cur.count = g.next() }\n\nfunc main() {\n\tg := game{cur: &badge{}}\n\tg.play()\n\tfmt.Println(g.cur.count, g.n)\n}",
	"a tested field and its owner":           "type badge struct{ count int }\ntype game struct {\n\tlast *badge\n\tn    int\n}\n\nfunc (g *game) next() int { g.n++; return g.n }\n\nfunc (g *game) play() {\n\tif g.last != nil {\n\t\tg.next()\n\t\tfmt.Println(g.last.count)\n\t}\n}\n\nfunc main() {\n\tg := game{last: &badge{3}}\n\tg.play()\n\tg.last = nil\n\tg.play()\n\tfmt.Println(g.n)\n}",
	"a method changes part of a shared":      "type pos struct{ x int }\n\nfunc (p *pos) step() { p.x++ }\n\ntype unit struct{ at pos }\n\nfunc main() {\n\tunits := []*unit{{}}\n\tunits[0].at.step()\n\tfmt.Println(units[0].at.x)\n}",
	"lists with and without nil":             "type badge struct{ count int }\n\nfunc total(all []*badge) int {\n\tn := 0\n\tfor _, b := range all {\n\t\tif b != nil {\n\t\t\tn += b.count\n\t\t}\n\t}\n\treturn n\n}\n\nfunc main() {\n\tfmt.Println(total([]*badge{{1}, nil}), total([]*badge{{2}, {3}}))\n}",
	"a second result tested for nil":         "type badge struct{ count int }\n\nfunc get() (*badge, bool) { return &badge{4}, true }\n\nfunc main() {\n\tb, ok := get()\n\tif ok && b != nil {\n\t\tfmt.Println(b.count)\n\t}\n}",
	"a promoted method keeps its receiver":   "type badge struct{ count int }\n\nfunc (b *badge) keep() *badge { return b }\n\ntype outer struct {\n\tbadge\n\tn int\n}\n\nfunc main() {\n\to := &outer{}\n\tk := o.keep()\n\tk.count = 4\n\tfmt.Println(o.count)\n}",
	"a record with a nil list":               "type bag struct{ seen []string }\n\nfunc main() {\n\tb := bag{seen: nil}\n\tfmt.Println(len(b.seen))\n\tb.seen = append(b.seen, \"x\")\n\tfmt.Println(len(b.seen))\n}",
	"converted text passed during a change":  "type kind string\n\nfunc (k kind) text() string { return string(k) }\n\ntype badge struct {\n\tkind kind\n\tat   int\n}\n\nfunc (b *badge) note(s string) { b.at += len(s) }\n\nfunc made(s string) kind { return kind(s + \"d\") }\n\nfunc main() {\n\tb := badge{made(\"re\"), 0}\n\tb.note(string(b.kind))\n\tfmt.Println(b.kind.text(), b.at)\n}",
	"a loop's list changed by its own call":  "type badge struct{ count int }\n\nfunc (b *badge) bump() { b.count++ }\n\nfunc main() {\n\tall := []badge{{1}, {2}}\n\tfor _, b := range all {\n\t\tall[0].bump()\n\t\tall[1].bump()\n\t\tfmt.Println(b.count)\n\t}\n}",
	"an item appended that its owner counts": "type pile struct {\n\tall []int\n\tn   int\n}\n\nfunc (p *pile) next() int { p.n++; return p.n }\n\nfunc main() {\n\tp := pile{}\n\tp.all = append(p.all, p.next())\n\tp.all = append(p.all, p.n, p.next())\n\tfmt.Println(len(p.all), p.all[0], p.all[1], p.all[2])\n}",
	"an item appended that its list makes":   "type pile struct{ all []int }\n\nfunc (p *pile) next() int { p.all = append(p.all, 7); return len(p.all) }\n\nfunc main() {\n\tp := pile{}\n\tp.all = append(p.all, p.next())\n\tfmt.Println(len(p.all), p.all[0])\n}",
	"rows with a nil list":                   "func main() {\n\trows := [][]int{nil, {1}}\n\trows = append(rows, nil)\n\tfmt.Println(len(rows), len(rows[0]), len(rows[1]), len(rows[2]))\n}",
	"records compared in a loop":             "type person struct {\n\tname string\n\tage  int\n}\n\nfunc main() {\n\tpeople := []person{{\"a\", 1}, {\"b\", 2}}\n\tb := person{\"b\", 2}\n\tfor _, c := range people {\n\t\tif c == b {\n\t\t\tfmt.Println(c.name)\n\t\t}\n\t}\n}",
	"an array at an index the call moves":    "type ring struct {\n\tfixed [3]int\n\tat    int\n}\n\nfunc (r *ring) step() int { r.at++; return r.at }\n\nfunc turn(r *ring) { (*r).fixed[(*r).at] = r.step() }\n\nfunc main() {\n\tr := ring{}\n\tturn(&r)\n\tfmt.Println(r.fixed[0], r.fixed[1], r.fixed[2])\n}",
}

func written(program string, parts map[string]string) string {
	used := map[string]bool{}
	text := program
	for grown := true; grown; {
		grown = false
		for _, word := range usesWord.FindAllString(text, -1) {
			part := parts[word]
			if part != "" && !used[part] {
				used[part], grown = true, true
				text += "\n\n" + part
			}
		}
	}
	imports := ""
	for _, path := range []string{"bufio", "errors", "fmt", "io", "log", "os", "strconv", "strings", "sync", "time"} {
		if regexp.MustCompile(`\b`+path+`\.[A-Z]`).MatchString(text) && !strings.Contains(text, "import \""+path+"\"") {
			imports += "\t\"" + path + "\"\n"
		}
	}
	return "package main\n\nimport (\n" + imports + ")\n\n" + text + "\n"
}

func filled(h holder, body string) string {
	body = strings.NewReplacer("FIELD", h.field, "VALUE", h.value, "POINTER", h.pointer).Replace(body)
	body = strings.ReplaceAll(body, "(*b).", "b.")
	return strings.Replace(h.program, "BODY", body, 1)
}

func heldCases() []heldCase {
	var all []heldCase
	for _, from := range families() {
		for _, h := range from.holders {
			for _, use := range from.uses {
				program := filled(h, use.body)
				source := written(program, from.parts)
				all = append(all, heldCase{h.name, from.prefix + use.name, source, false}, heldCase{h.name + inTwoPackages, from.prefix + use.name, source, true})
				if from.prefix == "" {
					shared := strings.Replace(program, "func main() {\n", "func main() {\n\tstir()\n", 1)
					all = append(all, heldCase{h.name + ", others shared", use.name, written(shared, from.parts), false})
				}
				for _, s := range surroundings {
					all = append(all, heldCase{h.name + ", " + s.name, from.prefix + use.name, written(filled(h, s.around(use.body)), from.parts), false})
				}
			}
		}
	}
	for _, f := range fillings {
		for _, use := range genericUses {
			body := strings.NewReplacer("ARG", f.made, "ONE", f.one, "TWO", f.two, "SHOW", f.show).Replace(use.body)
			all = append(all, heldCase{f.name, "generic: " + use.name, written("func main() {\n\t"+body+"\n}", genericParts), false})
		}
	}
	for _, name := range slices.Sorted(maps.Keys(toldPrograms)) {
		all = append(all, heldCase{name, "told", written(toldPrograms[name], nil), false})
	}
	return all
}

type ending struct {
	prints string
	well   bool
}

func runsEveryCase(t *testing.T, path string, files map[string]string, asked int) map[string]ending {
	t.Helper()
	run := exec.Command(path)
	run.Dir = t.TempDir()
	for name, text := range filesToRead {
		if err := writeBelow(run.Dir, name, []byte(text)); err != nil {
			t.Fatal(err)
		}
	}
	out, err := run.Output()
	endings, last := endingsIn(string(out))
	if err != nil || len(endings) != asked {
		t.Errorf("%s ran %d of %d cases and stopped in %s: %s\n%s", filepath.Base(path), len(endings), asked, last, howItStopped(err), files[last+"/main.go"])
	}
	return endings
}

func endingsIn(out string) (endings map[string]ending, last string) {
	endings = map[string]ending{}
	for _, one := range strings.Split(out, "\x1e")[1:] {
		name, rest, _ := strings.Cut(one, "\n")
		prints, well, _ := strings.Cut(rest, "\x1f")
		endings[name], last = ending{prints, well == "true\n"}, name
	}
	return endings, last
}

func howItStopped(err error) string {
	var exit *exec.ExitError
	if errors.As(err, &exit) {
		return fmt.Sprintf("%v\n%s", err, exit.Stderr)
	}
	return fmt.Sprint(err)
}

func TestARunThatStopsEarlyNamesItsLastCase(t *testing.T) {
	endings, last := endingsIn("\x1ecase_0\na\n\x1ftrue\n\x1ecase_1\nb")
	if last != "case_1" || len(endings) != 2 || endings["case_0"] != (ending{"a\n", true}) || endings["case_1"] != (ending{"b", false}) {
		t.Errorf("stopped in %q with %v", last, endings)
	}
	err := &exec.ExitError{ProcessState: &os.ProcessState{}, Stderr: []byte("fatal error: x")}
	if got := howItStopped(err); !strings.Contains(got, "fatal error: x") {
		t.Errorf("the crash isn't shown: %q", got)
	}
}

func TestPlainUsesOfWhatIsHeld(t *testing.T) {
	cases := heldCases()
	results := ranCases(t, cases)
	for _, row := range neverGo(cases, results) {
		t.Errorf("%s\n%s", row, howToAddARow)
	}
	translated := map[[2]string]bool{}
	for i, one := range cases {
		translated[[2]string{one.name, one.use}] = results[i] == caseResult{}
	}
	mixed := randomCases(func(holder, use string) bool { return translated[[2]string{holder, use}] })
	mixedResults := ranCases(t, mixed)
	refused := 0
	for _, r := range mixedResults {
		if r.refused != "" {
			refused++
		}
	}
	t.Logf("%d of %d random programs are translated", len(mixed)-refused, len(mixed))
	reportWrong(t, append(slices.Clone(cases), mixed...), append(slices.Clone(results), mixedResults...))
	if got := refusedUses(cases, results); got != refusedBefore(t) {
		if *updateUses {
			if err := os.WriteFile(refusedUsesFile, []byte(got), 0600); err != nil {
				t.Fatal(err)
			}
			return
		}
		t.Errorf("the refused uses changed. Read them, then run this test with -update-uses:\n%s\n%s", got, howToAddARow)
	}
}

func ranCases(t *testing.T, cases []heldCase) []caseResult {
	t.Helper()
	results := make([]caseResult, len(cases))
	ids := make([]string, len(cases))
	files := map[string]string{"go.mod": "module held\n\ngo 1.27\n"}
	for i, one := range cases {
		ids[i] = fmt.Sprintf("case_%d", i)
		files[ids[i]+"/main.go"] = one.source
		if one.apart {
			main, shared, ok := twoPackages("held/"+ids[i], one.source)
			if !ok {
				results[i].refused = notGo + "it can't be split into two packages"
				continue
			}
			files[ids[i]+"/main.go"], files[ids[i]+"/"+shelfPackage+"/"+shelfPackage+".go"] = main, shared
		}
	}
	loaded, err := packages.Load(loadConfig(packages.LoadAllSyntax, writeModule(t, files), runtime.GOOS+"/"+runtime.GOARCH, buildFlags{}), "./...")
	if err != nil {
		t.Fatal(err)
	}
	byPath := map[string]*packages.Package{}
	for _, p := range loaded {
		byPath[p.PkgPath] = p
	}

	rust := t.TempDir()
	accepted := make([]bool, len(cases))
	var libraries []string
	for i, one := range cases {
		if results[i].refused != "" {
			continue
		}
		p := byPath["held/"+ids[i]]
		if p == nil {
			t.Fatalf("%s isn't loaded", ids[i])
		}
		program := []*packages.Package{p}
		if one.apart {
			program = []*packages.Package{byPath["held/"+ids[i]+"/"+shelfPackage], p}
		}
		if at := slices.IndexFunc(program, func(p *packages.Package) bool { return len(p.Errors) > 0 }); at >= 0 {
			results[i].refused = notGo + program[at].Errors[0].Msg
			continue
		}
		var random bool
		results[i].refused, results[i].wrong, random = translatedInto(filepath.Join(rust, ids[i]), program...)
		if random && len(libraries) == 0 {
			libraries = []string{"--extern=fastrand=" + drawLibrary(t)}
		}
		accepted[i] = results[i].refused == "" && results[i].wrong == ""
	}
	compareHeld(t, rust, files, ids, accepted, results, libraries)
	return results
}

const (
	notGo         = "not Go: "
	inTwoPackages = ", in two packages"
)

func neverGo(cases []heldCase, results []caseResult) []string {
	complaints, fine := map[string]string{}, map[string]bool{}
	for i, one := range cases {
		for _, row := range []string{"the holder " + one.name, "the use " + one.use} {
			if why, bad := strings.CutPrefix(results[i].refused, notGo); bad {
				complaints[row] = why + "\n" + one.source
			} else {
				fine[row] = true
			}
		}
	}
	var rows []string
	for _, row := range slices.Sorted(maps.Keys(complaints)) {
		if !fine[row] {
			rows = append(rows, row+" is never Go: "+complaints[row])
		}
	}
	return rows
}

func TestARowThatIsNeverGoIsNamed(t *testing.T) {
	cases := []heldCase{{name: "good", use: "good"}, {name: "good", use: "bad"}, {name: "bad", use: "good"}, {name: "bad", use: "bad"}}
	results := []caseResult{{}, {refused: notGo + "x"}, {refused: "a rule"}, {refused: notGo + "x"}}
	if got := neverGo(cases, results); len(got) != 1 || !strings.HasPrefix(got[0], "the use bad is never Go: x") {
		t.Errorf("only the use bad should be named: %q", got)
	}
}

func TestAWayToHoldIsSaidAsItWasTried(t *testing.T) {
	tried := map[string]bool{"a": true, "a, others shared": true, "b": true, "b, others shared": true, "a, in an if": true}
	got := strings.Join(heldBothWays([]string{"a", "a, in an if", "b", "b, others shared"}, tried), "; ")
	if want := "a (only when nothing is shared); a, in an if; b"; got != want {
		t.Errorf("got %q, want %q", got, want)
	}
}

func TestWrittenProgramsImportWhatTheyUse(t *testing.T) {
	got := written("func main() {\n\tfmt.Println(errors.New(\"a\"), strconv.Itoa(1), mylog.Print)\n}", nil)
	if !strings.Contains(got, "import (\n\t\"errors\"\n\t\"fmt\"\n\t\"strconv\"\n)") {
		t.Error(got)
	}
}

func reportWrong(t *testing.T, cases []heldCase, results []caseResult) {
	t.Helper()
	type fault struct{ use, summary string }
	wrong := map[fault][]int{}
	var faults []fault
	for i, r := range results {
		if r.wrong == "" {
			continue
		}
		summary, _, _ := strings.Cut(r.wrong, "\n")
		one := fault{cases[i].use, summary}
		if wrong[one] == nil {
			faults = append(faults, one)
		}
		wrong[one] = append(wrong[one], i)
	}
	for _, one := range faults {
		var holders []string
		for _, i := range wrong[one] {
			holders = append(holders, cases[i].name)
		}
		i := wrong[one][0]
		t.Errorf("%s goes wrong for %d: %s\n%s\n%s", one.use, len(holders), strings.Join(holders, "; "), cases[i].source, results[i].wrong)
	}
}

const refusedUsesFile = "testdata/plain_uses_refused.txt"

func refusedBefore(t *testing.T) string {
	t.Helper()
	text, err := os.ReadFile(refusedUsesFile)
	if err != nil && !errors.Is(err, os.ErrNotExist) {
		t.Fatal(err)
	}
	return strings.ReplaceAll(string(text), "\r\n", "\n")
}

func refusedUses(cases []heldCase, results []caseResult) string {
	ran := 0
	tried, names := map[string]int{}, map[string]bool{}
	byUse := map[string]map[string][]string{}
	var uses []string
	for i, one := range cases {
		tried[one.use]++
		names[one.name] = true
		if results[i].refused == "" {
			ran++
			continue
		}
		if byUse[one.use] == nil {
			byUse[one.use] = map[string][]string{}
			uses = append(uses, one.use)
		}
		byUse[one.use][results[i].refused] = append(byUse[one.use][results[i].refused], one.name)
	}
	var out strings.Builder
	fmt.Fprintf(&out, "%d of %d programs are translated. The others are refused:\n", ran, len(cases))
	for _, use := range uses {
		fmt.Fprintf(&out, "\n%s\n", use)
		for _, why := range slices.Sorted(maps.Keys(byUse[use])) {
			everywhere := len(byUse[use][why]) == tried[use]
			if !strings.Contains(use, ": ") && use != "told" {
				byUse[use][why] = heldBothWays(byUse[use][why], names)
			}
			ways := strings.Join(byUse[use][why], "; ")
			if everywhere {
				ways = "every way to hold it"
			}
			fmt.Fprintf(&out, "\t%s\n\t\t%s\n", why, ways)
		}
	}
	return out.String()
}

func heldBothWays(names []string, tried map[string]bool) []string {
	const shared = ", others shared"
	var short []string
	for _, name := range names {
		alone, others := strings.CutSuffix(name, shared)
		switch {
		case !others && (slices.Contains(names, name+shared) || !tried[name+shared]):
			short = append(short, name)
		case !others:
			short = append(short, name+" (only when nothing is shared)")
		case !slices.Contains(names, alone):
			short = append(short, alone+" (only when others are shared)")
		}
	}
	return short
}

func translatedInto(folder string, program ...*packages.Package) (refused, wrong string, random bool) {
	defer func() {
		if failure := recover(); failure != nil {
			wrong = fmt.Sprint("the translator panics: ", failure)
		}
	}()
	out := plain.Emit(program...)
	if len(out.Refusals) > 0 {
		var reasons []string
		for _, r := range out.Refusals {
			reasons = append(reasons, usesFolder.ReplaceAllString(r.Reason, ""))
		}
		slices.Sort(reasons)
		return strings.Join(slices.Compact(reasons), "; "), "", false
	}
	files := maps.Clone(out.Helpers)
	if files == nil {
		files = map[string]string{}
	}
	for _, file := range out.Files {
		files[file.Module+".rs"] += usesMark.ReplaceAllString(file.Rust, "")
	}
	for name, text := range files {
		if err := writeBelow(folder, name, []byte(text)); err != nil {
			return "", err.Error(), false
		}
	}
	return "", "", out.Random
}

func drawLibrary(t *testing.T) string {
	t.Helper()
	dir := writeModule(t, map[string]string{
		"Cargo.toml": fmt.Sprintf(plainManifest, "draws") + "\n[dependencies]\n" + randomDependency + "\n",
		"src/lib.rs": "",
	})
	build := exec.Command("cargo", "build", "-j2", "-p", "fastrand", "--message-format=json", "--target-dir", dir)
	build.Dir = dir
	out, err := build.Output()
	if err != nil {
		t.Fatal(howItStopped(err))
	}
	messages := json.NewDecoder(bytes.NewReader(out))
	for messages.More() {
		var artifact struct {
			Reason    string
			Target    struct{ Name string }
			Filenames []string
		}
		if err := messages.Decode(&artifact); err != nil {
			t.Fatal(err)
		}
		if artifact.Reason == "compiler-artifact" && artifact.Target.Name == "fastrand" {
			for _, path := range artifact.Filenames {
				if filepath.Ext(path) == ".rlib" {
					return path
				}
			}
		}
	}
	t.Fatalf("cargo did not report a fastrand library in %s", out)
	return ""
}

const roomForWindowsExceptions = `//go:noinline
func roomForWindowsExceptions() byte {
	var room [64 << 10]byte
	room[len(os.Args)] = 1
	return room[len(os.Args)-1]
}`

func compareHeld(t *testing.T, rust string, files map[string]string, ids []string, accepted []bool, results []caseResult, libraries []string) {
	t.Helper()
	for i, id := range ids {
		if !accepted[i] {
			continue
		}
		path := filepath.Join(rust, id, "main.rs")
		text, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, usesRust.ReplaceAll(text, []byte("pub fn main()")), 0600); err != nil {
			t.Fatal(err)
		}
	}
	rustBinary := filepath.Join(rust, "in-rust.exe")
	for !compiledTogether(t, rust, rustBinary, ids, accepted, results, libraries) {
	}

	goRun := map[string]string{"go.mod": files["go.mod"]}
	goImports, goCalls := "", ""
	for i, id := range ids {
		if !accepted[i] {
			continue
		}
		source := usesPackage.ReplaceAllString(files[id+"/main.go"], "package "+id)
		goRun[id+"/main.go"] = usesMain.ReplaceAllString(source, "func Main()")
		if shared := id + "/" + shelfPackage + "/" + shelfPackage + ".go"; files[shared] != "" {
			goRun[shared] = files[shared]
		}
		goImports += "\t\"held/" + id + "\"\n"
		goCalls += fmt.Sprintf("\trun(%q, %s.Main)\n", id, id)
	}
	goRun["main.go"] = "package main\n\nimport (\n\t\"fmt\"\n\t\"os\"\n" + goImports + ")\n\n" + roomForWindowsExceptions + "\n\nfunc run(name string, use func()) {\n\tfmt.Printf(\"\\x1e%s\\n\", name)\n\tdefer func() { fmt.Printf(\"\\x1f%t\\n\", recover() == nil) }()\n\troomForWindowsExceptions()\n\tuse()\n}\n\nfunc main() {\n" + goCalls + "}\n"
	goBinary := filepath.Join(t.TempDir(), "in-go.exe")
	build := exec.Command("go", "build", "-p", "2", "-o", goBinary, ".")
	build.Dir = writeModule(t, goRun)
	if out, err := build.CombinedOutput(); err != nil {
		t.Fatalf("%v\n%s", err, out)
	}
	asked := 0
	for i := range ids {
		if accepted[i] {
			asked++
		}
	}
	inGo, inRust := runsEveryCase(t, goBinary, files, asked), runsEveryCase(t, rustBinary, files, asked)
	for i, id := range ids {
		if !accepted[i] {
			continue
		}
		want, ran := inGo[id]
		got, alsoRan := inRust[id]
		if ran && alsoRan && (got.well != want.well || !samePlainOutput(want.prints, got.prints)) {
			results[i].wrong = fmt.Sprintf("Go prints %q and ends well: %t. Rust prints %q and ends well: %t.", want.prints, want.well, got.prints, got.well)
		}
	}
}

func compiledTogether(t *testing.T, rust, binary string, ids []string, accepted []bool, results []caseResult, libraries []string) bool {
	t.Helper()
	modules, calls := "", ""
	number := map[string]int{}
	for i, id := range ids {
		if accepted[i] {
			number[id] = i
			modules += fmt.Sprintf("#[path = \"%s/main.rs\"]\nmod %s;\n", id, id)
			calls += fmt.Sprintf("    run(%q, %s::main);\n", id, id)
		}
	}
	top := filepath.Join(rust, "main.rs")
	if err := os.WriteFile(top, []byte(modules+"fn run(name: &str, held: fn()) {\n    println!(\"\\u{1e}{name}\");\n    let ended = std::panic::catch_unwind(held).is_ok();\n    println!(\"\\u{1f}{ended}\");\n}\n\nfn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n"+calls+"}\n"), 0600); err != nil {
		t.Fatal(err)
	}
	build := exec.Command("rustc", "--edition=2024", "--cap-lints=allow", "--error-format=json", "-Ccodegen-units=2", "-o", binary, top)
	build.Args = append(build.Args, libraries...)
	var messages bytes.Buffer
	build.Stderr = &messages
	failure := build.Run()
	if failure == nil {
		return true
	}
	found := false
	for line := range strings.Lines(messages.String()) {
		var message struct {
			Level, Rendered string
			Spans           []struct {
				Name string `json:"file_name"`
			}
		}
		if err := json.Unmarshal([]byte(line), &message); err != nil || message.Level != "error" {
			continue
		}
		for _, span := range message.Spans {
			i, known := number[usesCase.FindString(span.Name)]
			if known {
				found, accepted[i] = true, false
				if !strings.Contains(results[i].wrong, message.Rendered) {
					results[i].wrong += message.Rendered
				}
			}
		}
	}
	if !found {
		t.Fatalf("%v\n%s", failure, messages.String())
	}
	return false
}
