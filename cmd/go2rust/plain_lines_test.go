package main

import "strings"

const roughLines = " one \n\ttwo;\n\u03bb\xff x\u3000\nxy\n   \n"

const readsLines = "func main() {\n\tfile, err := os.Open(\"rough.txt\")\n\tif err != nil {\n\t\tfmt.Println(err)\n\t\treturn\n\t}\n\tdefer file.Close()\n\tlines := bufio.NewScanner(file)\n\tLOOP\n}"

var lineParts = map[string]string{
	"same":  "func same(s string) string { return s }",
	"tidy":  "func tidy(s string) (string, bool) { return strings.TrimSpace(s), s != \"\" }",
	"cut":   "func cut(s string) (string, int) { return s[1:], len(s) }",
	"wrap":  "func wrap(s string) string { row := \"<\" + s; return row + \">\" }",
	"named": "func named(s string) (t string, ok bool) { t, ok = tidy(s); return }",
	"save":  "func save(s string, t string) { out, err := os.Create(\"out.txt\"); if err != nil { fmt.Println(err); return }; defer out.Close(); out.WriteString(s + \"|\"); out.WriteString(strings.TrimSpace(t) + s[1:]); out.WriteString(t) }",
	"read":  "func read(s string) (string, error) { if s == \"\" { return \"\", fmt.Errorf(\"empty\") }; return s, nil }",
	"label": "func label(n int) string { if n > 2 { return \"long\" }; return \"short\" }",
}

var lineLoops = []struct{ name, loop, value string }{
	{"line", "for lines.Scan() {\n\tline := lines.Text()\n\tBODY\n\tfmt.Println(line)\n}", "line"},
	{"saved line", "var saved []string\nfor lines.Scan() { saved = append(saved, lines.Text()) }\nfor _, line := range saved {\n\tBODY\n\tfmt.Println(line)\n}", "line"},
	{"line that grows", "for lines.Scan() {\n\tline := lines.Text()\n\tline += \"~\"\n\tBODY\n\tfmt.Println(line)\n}", "line"},
	{"call that reads it", "for lines.Scan() {\n\tBODY\n}", "lines.Text()"},
	{"line kept from the loop's start", "last := \"\"\nfor lines.Scan() {\n\tlast = lines.Text()\n\tBODY\n}\nfmt.Println(last)", "last"},
	{"line kept after another statement", "last := \"\"\nn := 0\nfor lines.Scan() {\n\tn++\n\tlast = lines.Text()\n\tBODY\n}\nfmt.Println(last, n)", "last"},
	{"lines added up", "all := \"\"\nfor lines.Scan() {\n\tall += lines.Text()\n\tBODY\n}\nfmt.Println(all)", "all"},
	{"builder", "var all strings.Builder\nfor lines.Scan() {\n\tall.WriteString(lines.Text())\n\tBODY\n}\nfmt.Println(all.String())", "all.String()"},
	{"trimmed line", "for lines.Scan() {\n\tline := strings.TrimSpace(lines.Text())\n\tBODY\n\tfmt.Println(line)\n}", "line"},
	{"part of a line", "for lines.Scan() {\n\tline := lines.Text()[1:]\n\tBODY\n\tfmt.Println(line)\n}", "line"},
	{"joined line", "for lines.Scan() {\n\tline := \"<\" + lines.Text()\n\tBODY\n\tfmt.Println(line)\n}", "line"},
	{"result", "for lines.Scan() {\n\tline := lines.Text()\n\tBODY\n\tfmt.Println(line)\n}", "same(line)"},
	{"variable set from a result", "for lines.Scan() {\n\tline := same(lines.Text())\n\tBODY\n\tfmt.Println(line)\n}", "line"},
	{"first of two results", "for lines.Scan() {\n\tline, ok := tidy(lines.Text())\n\tBODY\n\tfmt.Println(line, ok)\n}", "line"},
	{"trimmed line in an if's header", "for lines.Scan() {\n\tif line := strings.TrimSpace(lines.Text()); line != \"\" {\n\t\tBODY\n\t}\n}", "line"},
	{"trimmed line with its test in an if's header", "for lines.Scan() {\n\tif line, ok := tidy(lines.Text()); ok {\n\t\tBODY\n\t}\n}", "line"},
}

func lineHolders() []holder {
	all := []holder{{name: "parameter given a line", program: strings.Replace(readsLines, "LOOP", "for lines.Scan() {\n\tuse(lines.Text())\n}", 1) + "\n\nfunc use(line string) {\n\tBODY\n\tfmt.Println(line)\n}", value: "line"}}
	for _, one := range lineLoops {
		all = append(all, holder{name: one.name, program: strings.Replace(readsLines, "LOOP", one.loop, 1), value: one.value})
	}
	return all
}

var lineUses = []heldUse{
	readByte,
	{"print", `fmt.Println(VALUE)`},
	{"print beside others", `fmt.Println("n", 1, VALUE, true)`},
	{"print in a pattern", `fmt.Printf("%d [%s] %v\n", 1, VALUE, VALUE)`},
	{"join and print", `fmt.Println("<" + VALUE + ">")`},
	{"join, keep and join again", `row := "<" + VALUE; whole := row + ">"; fmt.Println(whole, row)`},
	{"join after two fixed texts", `s := "a" + ("bc" + VALUE); fmt.Println(s)`},
	{"join after other text", `name := label(len(VALUE)); s := name + VALUE; fmt.Println(s)`},
	{"join a part", `s := VALUE[1:] + ";"; fmt.Println(s)`},
	{"join trimmed text", `s := strings.TrimSpace(VALUE) + ";"; fmt.Println(s)`},
	{"measure", `fmt.Println(len(VALUE))`},
	{"measure a part", `fmt.Println(len(VALUE[1:]))`},
	{"join with itself", `fmt.Println(len(VALUE + VALUE))`},
	{"join with a suffix", `fmt.Println(len(VALUE + "!"))`},
	{"measure a join", `fmt.Println(len("a" + VALUE))`},
	{"measure trimmed text", `fmt.Println(len(strings.TrimSpace(VALUE)))`},
	{"test a part's length", `if len(VALUE[1:]) == 1 { fmt.Println("one") }; if len(VALUE[1:]) > 0 { fmt.Println("some") }`},
	{"compare two lengths", `if len(VALUE) < len("a"+VALUE) { fmt.Println("longer") }`},
	{"compare with text", `fmt.Println(VALUE == "xy", VALUE != "xy")`},
	{"compare a part", `fmt.Println(VALUE[1:] == "y", VALUE[:1] == "")`},
	{"compare a join", `fmt.Println("a"+VALUE == "axy", "a"+VALUE != "")`},
	{"compare trimmed text", `fmt.Println(strings.TrimSpace(VALUE) == "", strings.TrimSpace(VALUE) == "one")`},
	{"test its ends", `fmt.Println(strings.HasPrefix(VALUE, " o"), strings.HasSuffix(VALUE, ";"))`},
	{"test a part's ends", `fmt.Println(strings.HasPrefix(VALUE[1:], "o"), strings.HasSuffix("a"+VALUE, "y"))`},
	{"trim", `fmt.Println(strings.TrimSpace(VALUE))`},
	{"trim a part", `fmt.Println(strings.TrimSpace(VALUE[1:]))`},
	{"trim a join", `s := strings.TrimSpace(" " + VALUE); fmt.Println(s)`},
	{"cut twice", `s := VALUE[1:][:1]; fmt.Println(s)`},
	{"cut a join", `s := ("ab" + VALUE)[1:]; fmt.Println(s)`},
	{"copy", `c := VALUE; fmt.Println(c, len(c))`},
	{"copy, then change the copy", `c := VALUE; c += "!"; fmt.Println(c)`},
	{"replace another text", `c := "x"; c = VALUE; fmt.Println(c); c = c[1:]; fmt.Println(c)`},
	{"add to another text", `c := "x"; c += VALUE + "y"; fmt.Println(c)`},
	{"add parts to another text", `c := "x"; c += VALUE[1:]; c += strings.TrimSpace(VALUE); fmt.Println(c)`},
	{"pass and return", `fmt.Println(same(VALUE))`},
	{"pass a part", `fmt.Println(same(VALUE[1:]))`},
	{"pass a join", `fmt.Println(same("a" + VALUE))`},
	{"pass trimmed text", `fmt.Println(same(strings.TrimSpace(VALUE)))`},
	{"pass and wrap", `fmt.Println(wrap(VALUE), wrap("fixed"))`},
	{"get a result and an error", `text, err := read(VALUE); if err != nil { fmt.Println(err) } else { fmt.Println(text) }`},
	{"get a result or stop", `text, err := read(VALUE); if err != nil { return }; text += "."; fmt.Println(text)`},
	{"get two results", `s, n := cut(VALUE); fmt.Println(s, n)`},
	{"get a named result", `s, ok := named(VALUE); fmt.Println(s, ok)`},
	{"write to a file", `save(VALUE, strings.TrimSpace(VALUE)+"\n"+VALUE[1:])`},
	{"build", `var b strings.Builder; b.WriteString(VALUE); b.WriteByte('!'); fmt.Println(b.String(), len(b.String()))`},
	{"switch", `switch { case VALUE == "": fmt.Println("none"); case strings.HasPrefix(VALUE, "x"): fmt.Println("x"); default: fmt.Println("other") }`},
	{"put a part in an if's header", `if x := VALUE[1:]; x != "" { fmt.Println(x, len(x)) }`},
	{"put in a list", `all := []string{VALUE}; fmt.Println(len(all))`},
	{"look up in a map", `m := map[string]int{"xy": 1}; fmt.Println(m[VALUE])`},
}
