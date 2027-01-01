package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"maps"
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

type lineHolder struct{ name, program, value string }

type lineUse struct{ name, body string }

const heldLines = " one \n\ttwo;\n\u03bb\xff x\u3000\nxy\n   \n"

const readsLines = "func main() {\n\tfile, err := os.Open(\"lines.txt\")\n\tif err != nil {\n\t\tfmt.Println(err)\n\t\treturn\n\t}\n\tdefer file.Close()\n\tlines := bufio.NewScanner(file)\n\tLOOP\n}"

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

var lineHolders = []lineHolder{
	{"line", "for lines.Scan() {\n\tline := lines.Text()\n\tBODY\n\tfmt.Println(line)\n}", "line"},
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
	{"parameter", "for lines.Scan() {\n\tuse(lines.Text())\n}", "line"},
}

var lineUses = []lineUse{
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

var (
	lineWord     = regexp.MustCompile(`\w+`)
	linePosition = regexp.MustCompile(`/\*\x01.*?\*/`)
	lineCase     = regexp.MustCompile(`case_\d+`)
)

func lineProgram(h lineHolder, use lineUse) string {
	body := strings.ReplaceAll(use.body, "VALUE", h.value)
	text := strings.Replace(readsLines, "LOOP", strings.Replace(h.program, "BODY", body, 1), 1)
	if h.name == "parameter" {
		text += "\n\nfunc use(line string) {\n\t" + body + "\n\tfmt.Println(line)\n}"
	}
	used := map[string]bool{}
	for grown := true; grown; {
		grown = false
		for _, word := range lineWord.FindAllString(text, -1) {
			if part := lineParts[word]; part != "" && !used[word] {
				used[word], grown = true, true
				text += "\n\n" + part
			}
		}
	}
	imports := "\t\"bufio\"\n\t\"fmt\"\n\t\"os\"\n"
	if strings.Contains(text, "strings.") {
		imports += "\t\"strings\"\n"
	}
	return "package main\n\nimport (\n" + imports + ")\n\n" + text + "\n"
}

func TestPlainUsesOfLines(t *testing.T) {
	type one struct{ holder, use, source, refused, wrong string }
	cases := map[string]*one{}
	files := map[string]string{"go.mod": "module held\n\ngo 1.27\n"}
	var ids []string
	for _, h := range lineHolders {
		for _, use := range lineUses {
			id := fmt.Sprintf("case_%d", len(ids))
			ids = append(ids, id)
			cases[id] = &one{holder: h.name, use: use.name, source: lineProgram(h, use)}
			files[id+"/main.go"] = cases[id].source
		}
	}
	loaded, err := packages.Load(loadConfig(packages.LoadAllSyntax, writeModule(t, files), runtime.GOOS+"/"+runtime.GOARCH, buildFlags{}), "./...")
	if err != nil {
		t.Fatal(err)
	}
	rust := t.TempDir()
	accepted := map[string]bool{}
	for _, p := range loaded {
		id := strings.TrimPrefix(p.PkgPath, "held/")
		if len(p.Errors) > 0 {
			t.Fatalf("%v\n%s", p.Errors, cases[id].source)
		}
		out := plain.Emit(p)
		for _, r := range out.Refusals {
			cases[id].refused += r.Reason + "; "
		}
		if len(out.Refusals) > 0 {
			continue
		}
		accepted[id] = true
		written := map[string]string{}
		maps.Copy(written, out.Helpers)
		for _, file := range out.Files {
			written[file.Module+".rs"] += linePosition.ReplaceAllString(file.Rust, "")
		}
		written["main.rs"] = strings.Replace(written["main.rs"], "\nfn main()", "\npub fn main()", 1)
		for name, text := range written {
			if err := writeBelow(filepath.Join(rust, id), name, []byte(text)); err != nil {
				t.Fatal(err)
			}
		}
	}
	running := func() []string {
		return slices.DeleteFunc(slices.Clone(ids), func(id string) bool { return !accepted[id] })
	}

	binary := filepath.Join(rust, "in-rust.exe")
	for built := false; !built; {
		modules, calls := "", ""
		for _, id := range running() {
			modules += fmt.Sprintf("#[path = \"%s/main.rs\"]\nmod %s;\n", id, id)
			calls += fmt.Sprintf("    run(%q, %s::main);\n", id, id)
		}
		top := modules + "fn run(name: &str, held: fn()) {\n    println!(\"\\u{1e}{name}\");\n    let ended = std::panic::catch_unwind(held).is_ok();\n    println!(\"\\u{1f}{ended}\");\n}\n\nfn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n" + calls + "}\n"
		if err := writeBelow(rust, "main.rs", []byte(top)); err != nil {
			t.Fatal(err)
		}
		build := exec.Command("rustc", "--edition=2024", "--cap-lints=allow", "--error-format=json", "-Ccodegen-units=2", "-o", binary, filepath.Join(rust, "main.rs"))
		var messages bytes.Buffer
		build.Stderr = &messages
		failure := build.Run()
		built = failure == nil
		blamed := false
		for line := range strings.Lines(messages.String()) {
			var message struct {
				Level, Rendered string
				Spans           []struct {
					Name string `json:"file_name"`
				}
			}
			if json.Unmarshal([]byte(line), &message) != nil || message.Level != "error" {
				continue
			}
			for _, span := range message.Spans {
				if c := cases[lineCase.FindString(span.Name)]; c != nil {
					blamed, accepted[lineCase.FindString(span.Name)] = true, false
					c.wrong += message.Rendered
				}
			}
		}
		if !built && !blamed {
			t.Fatalf("%v\n%s", failure, messages.String())
		}
	}

	imports, calls := "", ""
	goFiles := map[string]string{"go.mod": files["go.mod"]}
	for _, id := range running() {
		source := strings.Replace(cases[id].source, "package main\n", "package "+id+"\n", 1)
		goFiles[id+"/main.go"] = strings.Replace(source, "\nfunc main()", "\nfunc Main()", 1)
		imports += "\t\"held/" + id + "\"\n"
		calls += fmt.Sprintf("\trun(%q, %s.Main)\n", id, id)
	}
	goFiles["main.go"] = "package main\n\nimport (\n\t\"fmt\"\n" + imports + ")\n\nfunc run(name string, use func()) {\n\tfmt.Printf(\"\\x1e%s\\n\", name)\n\tdefer func() { fmt.Printf(\"\\x1f%t\\n\", recover() == nil) }()\n\tuse()\n}\n\nfunc main() {\n" + calls + "}\n"
	goBinary := filepath.Join(t.TempDir(), "in-go.exe")
	build := exec.Command("go", "build", "-p", "2", "-o", goBinary, ".")
	build.Dir = writeModule(t, goFiles)
	if out, err := build.CombinedOutput(); err != nil {
		t.Fatalf("%v\n%s", err, out)
	}
	printed := func(path string) map[string]string {
		run := exec.Command(path)
		run.Dir = writeModule(t, map[string]string{"lines.txt": heldLines})
		out, err := run.Output()
		if err != nil {
			t.Errorf("%s stopped early: %v", filepath.Base(path), err)
		}
		all := map[string]string{}
		for _, part := range strings.Split(string(out), "\x1e")[1:] {
			name, rest, _ := strings.Cut(part, "\n")
			all[name] = rest
		}
		return all
	}
	inGo, inRust := printed(goBinary), printed(binary)
	for _, id := range running() {
		if inGo[id] == "" || inGo[id] != inRust[id] {
			cases[id].wrong = fmt.Sprintf("Go prints %q\nRust prints %q", inGo[id], inRust[id])
		}
	}

	refused := map[string][]string{}
	for _, id := range ids {
		c := cases[id]
		if c.wrong != "" {
			t.Errorf("%s, %s:\n%s\n%s", c.use, c.holder, c.source, c.wrong)
		}
		if c.refused != "" {
			refused[c.use+": "+c.refused] = append(refused[c.use+": "+c.refused], c.holder)
		}
	}
	t.Logf("%d of %d programs are translated. The others are refused:", len(running()), len(ids))
	for _, use := range slices.Sorted(maps.Keys(refused)) {
		t.Logf("%s (%d) %s", use, len(refused[use]), strings.Join(refused[use], ", "))
	}
}
