package main

var choiceParts = map[string]string{
	"dice":  "type dice struct {\n\tfaces []int\n\twords []string\n\tat    int\n}",
	"roll":  "func (d *dice) roll() int { d.at++; return d.faces[d.at-1] }",
	"word":  "func (d *dice) word() string { return d.words[d.roll()] }",
	"odd":   "func (d *dice) odd() bool { return d.roll() == 5 }",
	"mood":  "type mood string",
	"calm":  "const calm = mood(\"b\")",
	"feel":  "func (d *dice) feel() mood { if d.roll() == 6 { return calm }; return mood(\"a\") }",
	"fault": "type fault string\n\nfunc (f fault) Error() string { return string(f) }",
	"lost":  "const lost = fault(\"lost\")",
	"late":  "const late = fault(\"late\")",
	"fail":  "func (d *dice) fail() error { switch d.roll() { case 6: return lost; case 5: return late }; return nil }",
	"badge": "type badge struct {\n\tname  string\n\tcount int\n}",
	"card":  "func (d *dice) card() badge { return badge{\"a\", d.roll()} }",
	"pick":  "func (d *dice) pick(all []*badge) *badge { if d.roll() == 6 { return nil }; return all[0] }",
	"told":  "func told[T any](t T) T { fmt.Println(\"told\"); return t }",
}

const rollsDice = "func main() {\n\td := dice{faces: []int{6, 5, 1, 6, 5, 1, 0, 0, 0, 0, 0, 0, 0, 0}, words: []string{\"z\", \"a\", \"é\", \"\", \"b\", \"cc\", \"ddd\"}}\n\t"

func choiceHolder(name, before, first, value, second, after string) holder {
	return holder{name, rollsDice + before + "\n\tfor range 3 {\n\t\tBODY\n\t}\n\tfmt.Println(d.at, " + after + ")\n}", first, value, second}
}

var choiceHolders = []holder{
	choiceHolder("number from a call", "second := 5", "6", "d.roll()", "second", "second"),
	choiceHolder("number from a call in brackets", "second := 5", "6", "(d.roll())", "second", "second"),
	choiceHolder("sum with a call", "second := 6", "7", "d.roll() + 1", "second", "second"),
	choiceHolder("unsigned number from a call", "second := uint(5)", "6", "uint(d.roll())", "second", "second"),
	choiceHolder("number in a list", "second := 5", "6", "d.faces[len(d.words)-7]", "second", "second"),
	choiceHolder("number in a map", "second, all := 5, map[int]int{6: 6, 5: 5}", "6", "all[d.roll()]", "second", "second"),
	choiceHolder("truth from a call", "second := true", "false", "d.odd()", "second", "second"),
	choiceHolder("text from a call", "second := \"cc\"", "\"ddd\"", "d.word()", "second", "second"),
	choiceHolder("text in a list", "second := \"cc\"", "\"ddd\"", "d.words[d.roll()]", "second", "second"),
	choiceHolder("text in a list at a variable", "second, i := \"z\", len(d.words) - 1", "\"ddd\"", "d.words[i]", "second", "second"),
	choiceHolder("length of text from a call", "second := 2", "3", "len(d.word())", "second", "second"),
	choiceHolder("joined text", "second := \"cc!\"", "\"ddd!\"", "d.word() + \"!\"", "second", "second"),
	choiceHolder("text of its own type", "second := mood(\"a\")", "calm", "d.feel()", "second", "string(second)"),
	choiceHolder("text of a type's value", "second := \"a\"", "\"b\"", "string(d.feel())", "second", "second"),
	choiceHolder("the program's own error", "second := late", "lost", "d.fail()", "second", "second.Error()"),
	choiceHolder("record from a call", "first, second := badge{\"a\", 6}, badge{\"a\", 5}", "first", "d.card()", "second", "first.count, second.count"),
	choiceHolder("pointer from a call", "all := []*badge{{\"a\", 1}}; second := all[0]; second.count++", "nil", "d.pick(all)", "second", "second.count, all[0].count"),
}

var choiceUses = []heldUse{
	{"choose", `switch VALUE { case FIELD: fmt.Println("one"); case POINTER: fmt.Println("two"); default: fmt.Println("other") }`},
	{"choose a fixed value", `switch VALUE { case FIELD: fmt.Println("one"); default: fmt.Println("other") }`},
	{"choose and fall through", `switch VALUE { case FIELD: fmt.Println("one"); fallthrough; case POINTER: fmt.Println("two"); default: fmt.Println("other") }`},
	{"choose with the default first", `switch VALUE { default: fmt.Println("other"); case FIELD: fmt.Println("one"); case POINTER: fmt.Println("two") }`},
	{"choose between two at once", `switch VALUE { case FIELD, POINTER: fmt.Println("either"); default: fmt.Println("other") }`},
	{"choose from a call", `switch VALUE { case told(POINTER): fmt.Println("two"); case FIELD: fmt.Println("one") }`},
	{"choose a value kept in the header", `switch tag := VALUE; tag { case FIELD: fmt.Println("one"); case POINTER: fmt.Println("two"); default: fmt.Println("other") }`},
	{"choose by comparing", `if tag := VALUE; tag == FIELD { fmt.Println("one") } else if tag == POINTER { fmt.Println("two") }`},
}
