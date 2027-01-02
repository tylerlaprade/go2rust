package main

var packageRecords = []holder{
	{"package variable", "var kept = badge{\"a\", 1}\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept.name, kept.count)\n}", "kept", "kept", "&kept"},
	{"package variable from a call", "var kept = value()\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept.name, kept.count)\n}", "kept", "kept", "&kept"},
	{"package variable in a function", "var kept = badge{\"a\", 1}\n\nfunc use() {\n\tBODY\n}\n\nfunc main() {\n\tuse()\n\tfmt.Println(kept.name, kept.count)\n}", "kept", "kept", "&kept"},
	{"field of a package variable", "var whole = box{badge{\"a\", 1}, 2}\n\nfunc main() {\n\tBODY\n\tfmt.Println(whole.b.name, whole.n)\n}", "whole.b", "whole.b", "&whole.b"},
	{"item of a package list", "var every = []badge{{\"a\", 1}, {\"b\", 2}}\n\nfunc main() {\n\tBODY\n\tfmt.Println(every[0].name, len(every))\n}", "every[0]", "every[0]", "&every[0]"},
	{"item of a package array", "var every = [2]badge{{\"a\", 1}, {\"b\", 2}}\n\nfunc main() {\n\tBODY\n\tfmt.Println(every[0].name, len(every))\n}", "every[0]", "every[0]", "&every[0]"},
	{"loop value of a package list", "var every = []badge{{\"a\", 1}, {\"b\", 2}}\n\nfunc main() {\n\tfor _, b := range every {\n\t\tBODY\n\t}\n\tfmt.Println(every[0].name, len(every))\n}", "b", "b", "&b"},
	{"loop value of a package array", "var every = [2]badge{{\"a\", 1}, {\"b\", 2}}\n\nfunc main() {\n\tfor _, b := range every {\n\t\tBODY\n\t}\n\tfmt.Println(every[0].name, len(every))\n}", "b", "b", "&b"},
}

func packageTexts() []holder {
	var all []holder
	for _, from := range []struct{ name, value string }{{"fixed", `kind("red")`}, {"built", `made("re")`}} {
		v := from.value
		all = append(all,
			holder{from.name + " package variable", "var kept = " + v + "\n\nfunc main() {\n\tBODY\n\tfmt.Println(string(kept))\n}", "", "kept", ""},
			holder{from.name + " item of a package list", "var every = []kind{" + v + ", \"blue\"}\n\nfunc main() {\n\tBODY\n\tfmt.Println(string(every[0]))\n}", "", "every[0]", ""},
			holder{from.name + " item of a package array", "var every = [2]kind{" + v + ", \"blue\"}\n\nfunc main() {\n\tBODY\n\tfmt.Println(string(every[0]))\n}", "", "every[0]", ""},
			holder{from.name + " value of a package map", "var every = map[string]kind{\"a\": " + v + "}\n\nfunc main() {\n\tBODY\n\tfmt.Println(string(every[\"a\"]))\n}", "", "every[\"a\"]", ""},
			holder{from.name + " field of a package variable", "var whole = bag{" + v + ", 1}\n\nfunc main() {\n\tBODY\n\tfmt.Println(string(whole.k))\n}", "", "whole.k", ""},
			holder{from.name + " loop value of a package list", "var every = []kind{" + v + ", \"blue\"}\n\nfunc main() {\n\tfor _, k := range every {\n\t\tBODY\n\t}\n\tfmt.Println(string(every[0]))\n}", "", "k", ""},
		)
	}
	return all
}

var packageWords = []holder{
	{"word in a package variable", "var kept = \"a\"\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"word in a package variable from a call", "var kept = loud(\"a\")\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"word in a package list", "var every = []string{\"a\", \"b\"}\n\nfunc main() {\n\tBODY\n\tfmt.Println(every[0])\n}", "", "every[0]", ""},
	{"word in a package map", "var every = map[string]string{\"k\": \"a\"}\n\nfunc main() {\n\tBODY\n\tfmt.Println(every[\"k\"])\n}", "", "every[\"k\"]", ""},
	{"word in a package loop", "var every = []string{\"a\", \"b\"}\n\nfunc main() {\n\tfor _, w := range every {\n\t\tBODY\n\t}\n\tfmt.Println(every[0])\n}", "", "w", ""},
}

var packageReturns = []holder{
	{"returned from a package variable", "var kept = \"a\"\n\nfunc use() string {\n\tBODY\n\treturn \"none\"\n}\n\nfunc main() {\n\tfmt.Println(use())\n}", "", "kept", ""},
	{"returned from a package variable from a call", "var kept = loud(\"a\")\n\nfunc use() string {\n\tBODY\n\treturn \"none\"\n}\n\nfunc main() {\n\tfmt.Println(use())\n}", "", "kept", ""},
	{"returned from a package list", "var every = []string{\"a\", \"b\"}\n\nfunc use() string {\n\tBODY\n\treturn \"none\"\n}\n\nfunc main() {\n\tfmt.Println(use())\n}", "", "every[0]", ""},
}

var packageLists = []holder{
	{"package list", "var every = []string{\"a\", \"b\"}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every), every[0])\n}", "", "every", ""},
	{"package list from a call", "var every = list()\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every), every[0])\n}", "", "every", ""},
	{"package array", "var every = [2]string{\"a\", \"b\"}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every), every[0])\n}", "", "every", ""},
	{"row of a package list", "var rows = [][]string{{\"a\", \"b\"}}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(rows[0]), rows[0][0])\n}", "", "rows[0]", ""},
	{"list in a package map", "var rows = map[string][]string{\"k\": {\"a\", \"b\"}}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(rows[\"k\"]), rows[\"k\"][0])\n}", "", "rows[\"k\"]", ""},
	{"list field of a package variable", "var whole = shelf{[]string{\"a\", \"b\"}}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(whole.all), whole.all[0])\n}", "", "whole.all", ""},
}

var packageMaps = []holder{
	{"package map", "var every = map[string]int{\"a\": 1, \"b\": 2}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every), every[\"a\"])\n}", "", "every", ""},
	{"package map from a call", "var every = table()\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every), every[\"a\"])\n}", "", "every", ""},
}

var packageMapUses = []heldUse{
	{"loop over and print", `for k, x := range VALUE { if k == "b" { fmt.Println(k, x) } }`},
	{"loop over and call", `for k, x := range VALUE { if x == 2 { fmt.Println(named(x), k) } }`},
	{"loop over and leave", `for k := range VALUE { if k == "a" { fmt.Println(k); break } }`},
	{"loop over its values and stop", `n := 0; for _, x := range VALUE { if x > 1 { n = x; break } }; fmt.Println(n)`},
}

var numberParts = map[string]string{
	"level":  "type level int",
	"made":   "func made(n int) int { return n + 1 }",
	"twice":  "func twice(n int) int { return n * 2 }",
	"weight": "func weight(f float64) float64 { return f / 2 }",
	"step":   "const step = 3",
}

var packageNumbers = []holder{
	{"package number", "var kept = 3\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"package number from a call", "var kept = made(2)\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"package number from a constant", "var kept = 2*step - 3\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"package number left zero", "var kept int\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"item of a package list of numbers", "var every = []int{3, 4}\n\nfunc main() {\n\tBODY\n\tfmt.Println(every[0])\n}", "", "every[0]", ""},
	{"value of a package map of numbers", "var every = map[string]int{\"a\": 3}\n\nfunc main() {\n\tBODY\n\tfmt.Println(every[\"a\"])\n}", "", "every[\"a\"]", ""},
}

var numberUses = []heldUse{
	{"print", `fmt.Println(VALUE, -VALUE)`},
	{"add and multiply", `n := VALUE + 2*VALUE - 1; fmt.Println(n)`},
	{"divide", `n := 7; fmt.Println(n/(VALUE+1), n%(VALUE+1))`},
	{"copy, then change the copy", `n := VALUE; n += 2; fmt.Println(n, VALUE)`},
	{"compare", `fmt.Println(VALUE == 3, VALUE < 4, 3 == VALUE)`},
	{"switch", `switch VALUE { case 3: fmt.Println("three"); default: fmt.Println("other") }`},
	{"case of a switch", `n := 3; switch n { case VALUE: fmt.Println("same"); default: fmt.Println("other") }`},
	{"count up to", `for i := 0; i < VALUE; i++ { fmt.Println(i) }`},
	{"range up to", `for i := range VALUE { fmt.Println(i) }`},
	{"index", `l := []int{1, 2, 3, 4}; fmt.Println(l[VALUE], len(l[:VALUE]))`},
	{"make a list", `l := make([]int, VALUE); fmt.Println(len(l))`},
	{"convert", `fmt.Println(float64(VALUE)/2, uint8(VALUE), int64(VALUE), level(VALUE) == 3)`},
	{"shift", `fmt.Println(1<<VALUE, VALUE<<2)`},
	{"pass", `fmt.Println(twice(VALUE), weight(float64(VALUE)))`},
	{"use as a map key", `m := map[int]string{3: "x"}; fmt.Println(m[VALUE])`},
	{"set a map at it", `m := map[int]int{}; m[VALUE]++; fmt.Println(m[3])`},
	{"set it", `VALUE = 5`},
	{"add to it", `VALUE += 5`},
}

var packageFlags = []holder{
	{"package boolean", "var kept = true\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"package boolean from a call", "var kept = made(2) > 2\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"package boolean from a comparison", "var limit = made(2)\n\nvar kept = limit == 3\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
}

var flagUses = []heldUse{
	{"test", `if VALUE { fmt.Println("yes") }`},
	{"turn round", `if !VALUE { fmt.Println("no") }; fmt.Println(!VALUE)`},
	{"join", `b := VALUE && true || false; fmt.Println(b, VALUE == true)`},
	{"loop while", `n := 0; for VALUE && n < 2 { n++ }; fmt.Println(n)`},
}

var accentParts = map[string]string{
	"loud":  "func loud(s string) string { return strings.ToUpper(s) }",
	"parse": "func parse(s string) (int, error) { return strconv.Atoi(s) }",
	"upper": "func upper(all []string) string { out := \"\"; for _, s := range all { out += strings.ToUpper(s) }; return out }",
	"join":  "func join(a, b string) string { return a + b }",
}

var packageAccents = []holder{
	{"accented package variable", "var kept = \"é\"\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"accented package variable from a call", "var kept = join(\"r\", \"é\")\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"plain package variable", "var kept = \"red\"\n\nfunc main() {\n\tBODY\n\tfmt.Println(kept)\n}", "", "kept", ""},
	{"accented item of a package list", "var every = []string{\"é\", \"b\"}\n\nfunc main() {\n\tBODY\n\tfmt.Println(every[0])\n}", "", "every[0]", ""},
	{"accented value of a package map", "var every = map[string]string{\"k\": \"é\"}\n\nfunc main() {\n\tBODY\n\tfmt.Println(every[\"k\"])\n}", "", "every[\"k\"]", ""},
	{"accented loop value of a package list", "var every = []string{\"é\", \"b\"}\n\nfunc main() {\n\tfor _, w := range every {\n\t\tBODY\n\t}\n\tfmt.Println(every[0])\n}", "", "w", ""},
	{"accented text in a local", "func main() {\n\tw := \"é\"\n\tBODY\n\tfmt.Println(w)\n}", "", "w", ""},
}

var accentUses = []heldUse{
	{"make upper case", `fmt.Println(strings.ToUpper(VALUE))`},
	{"make upper case in a function", `fmt.Println(loud(VALUE))`},
	{"make upper case in a loop in a function", `fmt.Println(upper([]string{VALUE, "b"}))`},
	{"make upper case after joining", `s := VALUE + "a"; fmt.Println(strings.ToUpper(s), strings.ToLower(s))`},
	{"read as a number", `if _, err := strconv.Atoi(VALUE); err != nil { fmt.Println(err) }`},
	{"read as a number in a function", `if _, err := parse(VALUE); err != nil { fmt.Println(err) }`},
	{"print quoted", `fmt.Printf("%q %s\n", VALUE, VALUE)`},
	{"print in a width", `fmt.Printf("%5s|%-5s|\n", VALUE, VALUE)`},
	{"search", `fmt.Println(strings.Contains(VALUE, "e"), strings.Index(VALUE, "d"), strings.HasPrefix(VALUE, "r"))`},
	{"split", `for _, part := range strings.Split(VALUE, "") { fmt.Println(part) }`},
	{"trim and repeat", `fmt.Println(strings.TrimSpace(VALUE), strings.Repeat(VALUE, 2))`},
}

var waitParts = map[string]string{
	"step":   "const step = 2",
	"longer": "func longer(d time.Duration) time.Duration { return d + time.Millisecond }",
	"rest":   "func rest(d time.Duration) { time.Sleep(d) }",
}

var packageWaits = []holder{
	{"package wait", "var kept = 2 * time.Millisecond\n\nfunc main() {\n\tBODY\n\tfmt.Println(int64(kept))\n}", "", "kept", ""},
	{"package wait worked out", "var kept = step * time.Millisecond\n\nvar twice = 2 * kept\n\nfunc main() {\n\tBODY\n\tfmt.Println(int64(twice))\n}", "", "twice", ""},
	{"package wait from a call", "var kept = longer(time.Millisecond)\n\nfunc main() {\n\tBODY\n\tfmt.Println(int64(kept))\n}", "", "kept", ""},
	{"item of a package list of waits", "var every = []time.Duration{2 * time.Millisecond, time.Second}\n\nfunc main() {\n\tBODY\n\tfmt.Println(int64(every[0]))\n}", "", "every[0]", ""},
}

var waitUses = []heldUse{
	{"sleep", `time.Sleep(VALUE); fmt.Println("rested")`},
	{"sleep in a function", `rest(VALUE)`},
	{"multiply", `fmt.Println(int64(3 * VALUE))`},
	{"add", `d := VALUE + time.Second; fmt.Println(int64(d))`},
	{"compare", `fmt.Println(VALUE > time.Microsecond, VALUE == 2*time.Millisecond)`},
	{"count", `fmt.Println(int64(VALUE), int64(VALUE/time.Microsecond))`},
	{"copy, then change the copy", `d := VALUE; d *= 2; fmt.Println(int64(d))`},
}

var setParts = map[string]string{
	"known": "func known(all map[string]bool, k string) bool { return all[k] }",
	"marks": "func marks() map[string]bool { return map[string]bool{\"a\": true} }",
}

var packageSets = []holder{
	{"package set", "var every = map[string]bool{\"a\": true, \"b\": true}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every))\n}", "", "every", ""},
	{"empty package set", "var every = map[string]bool{}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every))\n}", "", "every", ""},
	{"made package set", "var every = make(map[string]bool)\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every))\n}", "", "every", ""},
	{"package set with a false", "var every = map[string]bool{\"a\": true, \"b\": false}\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every))\n}", "", "every", ""},
	{"package set from a call", "var every = marks()\n\nfunc main() {\n\tBODY\n\tfmt.Println(len(every))\n}", "", "every", ""},
}

var setUses = []heldUse{
	{"look up", `fmt.Println(VALUE["a"], VALUE["b"], VALUE["z"])`},
	{"test", `if VALUE["a"] { fmt.Println("yes") }; if !VALUE["b"] { fmt.Println("no") }`},
	{"look up and test", `v, ok := VALUE["b"]; fmt.Println(v, ok)`},
	{"look up by a variable", `for _, k := range []string{"a", "b", "z"} { fmt.Println(k, VALUE[k]) }`},
	{"look up in a function", `fmt.Println(known(VALUE, "a"))`},
	{"count", `n := 0; for _, on := range VALUE { if on { n++ } }; fmt.Println(n)`},
	{"add", `VALUE["c"] = true`},
}

func packageFamilies() []family {
	return []family{
		{prefix: "", holders: packageRecords, uses: recordUses, parts: recordParts},
		{prefix: "text: ", holders: packageTexts(), uses: textUses, parts: textParts},
		{prefix: "list: ", holders: packageLists, uses: listUses, parts: listParts},
		{prefix: "map: ", holders: packageMaps, uses: append(packageMapUses, mapUses...), parts: mapParts},
		{prefix: "word: ", holders: packageWords, uses: wordUses, parts: wordParts},
		{prefix: "return: ", holders: packageReturns, uses: wordReturns, parts: wordParts, leaves: true},
		{prefix: "number: ", holders: packageNumbers, uses: numberUses, parts: numberParts},
		{prefix: "boolean: ", holders: packageFlags, uses: flagUses, parts: numberParts},
		{prefix: "accent: ", holders: packageAccents, uses: accentUses, parts: accentParts},
		{prefix: "wait: ", holders: packageWaits, uses: waitUses, parts: waitParts},
		{prefix: "set: ", holders: packageSets, uses: setUses, parts: setParts},
	}
}
