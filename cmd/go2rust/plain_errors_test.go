package main

import (
	"fmt"
	"maps"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"

	"go2rust/plain"
)

var errorMakers = []string{
	`errors.New("fixed {text} 100%")`,
	`errors.New("")`,
	`errors.New(name)`,
	`errors.New("no " + name)`,
	`errors.New(fmt.Sprintf("%s has %d", name, n))`,
	`fmt.Errorf("fixed {text} 100%%")`,
	`fmt.Errorf("%s: %5d|%-4d|%t", name, n, n, n > 1)`,
}

type errorBody struct{ alone, besideValue string }

var libraryErrors = []errorBody{
	{`if n > 1 { if err := os.Mkdir("nowhere/a", 0755); err != nil { return err } }; return nil`, `if n > 1 { if err := os.Mkdir("nowhere/a", 0755); err != nil { return n, err } }; return n * 10, nil`},
	{`if n > 1 { return os.Mkdir("nowhere/a", 0755) }; return nil`, ""},
	{`if n > 1 { return os.MkdirAll("", 0755) }; return nil`, ""},
	{`if n > 1 { return os.Remove("nowhere/b") }; return nil`, ""},
	{`if n > 1 { return os.WriteFile("nowhere/c", []byte(name), 0644) }; return nil`, ""},
	{`if n < 2 { return nil }; file, err := os.Open("nowhere/d"); if err != nil { return err }; defer file.Close(); return nil`, `if n < 2 { return n, nil }; file, err := os.Open("nowhere/d"); if err != nil { return 0, err }; defer file.Close(); return n, nil`},
	{`if n < 2 { return nil }; file, err := os.Create("nowhere/e"); if err != nil { return fmt.Errorf("%s, %d: %w", name, n, err) }; defer file.Close(); return nil`, `if n < 2 { return n, nil }; file, err := os.Create("nowhere/e"); if err != nil { return n, fmt.Errorf("%s, %d: %w", name, n, err) }; defer file.Close(); return n, nil`},
	{`if n > 1 { err := os.Remove("nowhere/f"); if err != nil { fmt.Println("kept", err); return err } }; return nil`, `if n > 1 { err := os.Remove("nowhere/f"); if err != nil { fmt.Println("kept", err); return 0, err } }; return n, nil`},
	{`if n == 3 { return errors.New("own " + name) }; if n == 2 { if _, err := strconv.Atoi("4x"); err != nil { return err } }; if n == 1 { return os.Remove("nowhere/g") }; return nil`, `if n == 3 { return n, errors.New("own " + name) }; if n == 2 { if _, err := strconv.Atoi("4x"); err != nil { return n, err } }; if n == 1 { if err := os.Remove("nowhere/g"); err != nil { return n, fmt.Errorf("%v!", err) } }; return n, nil`},
}

func madeErrors() []errorBody {
	var all []errorBody
	for _, maker := range errorMakers {
		all = append(all, errorBody{"if n > 1 { return " + maker + " }\nreturn nil", "if n > 1 { return n, " + maker + " }\nreturn n * 10, nil"})
	}
	return all
}

var errorPasses = []string{
	`return MAKE(n, name)`,
	`if err := MAKE(n, name); err != nil { return err }; fmt.Println("passed"); return nil`,
	`err := MAKE(n, name); if err != nil { return err }; return nil`,
	`defer fmt.Println("deferred"); if err := MAKE(n, name); err != nil { return err }; return nil`,
	`if err := MAKE(n, name); err != nil { fmt.Println("saw", err); return err }; return nil`,
	`if err := MAKE(n, name); err != nil { return fmt.Errorf("pass: %w", err) }; return nil`,
	`if err := MAKE(n, name); err != nil { return fmt.Errorf("%v, %s", err, name) }; return nil`,
	`for i := range 3 { if err := MAKE(i+n, name); err != nil { return fmt.Errorf("%d: %s", i, err) } }; return nil`,
	`if err := MAKE(n, name); err == nil { return nil } else { return errors.New("again " + err.Error()) }`,
	`err := MAKE(n, name); if err != nil { fmt.Println("first", err) }; err = MAKE(n+1, name); if err != nil { return err }; return nil`,
}

var valuePasses = []string{
	`return MAKE(n, name)`,
	`v, err := MAKE(n, name); if err != nil { return 0, err }; return v + 1, nil`,
	`v, err := MAKE(n, name); if err != nil { return v, err }; v++; return v, nil`,
	`defer fmt.Println("deferred"); v, err := MAKE(n, name); if err != nil { return 0, err }; return v, nil`,
	`v, err := MAKE(n, name); if err != nil { return 0, fmt.Errorf("pass: %w", err) }; return v, nil`,
	`if v, err := MAKE(n, name); err == nil { return v, nil } else { return 0, fmt.Errorf("%s", err) }`,
	`sum := 0; for i := range 3 { v, err := MAKE(i+n, name); if err != nil { return sum, err }; sum += v }; return sum, nil`,
	`v, err := MAKE(n, name); if err != nil { return 0, err }; w, err := MAKE(n+1, name); if err != nil { return 0, fmt.Errorf("second: %w", err) }; return v + w, nil`,
}

var errorReads = []string{
	`if err := PASS(n, name); err != nil { fmt.Println("read", err) }`,
	`err := PASS(n, name); if err != nil { fmt.Printf("%v|%s\n", err, err.Error()) } else { fmt.Println("none") }`,
	`if err := PASS(n, name); err == nil { fmt.Println("none") } else { text := err.Error(); fmt.Println(len(text), text == name) }`,
	`if PASS(n, name) != nil { fmt.Println("bad") }`,
	`fmt.Println(PASS(n, name) == nil)`,
	`PASS(n, name); _ = PASS(n, name)`,
	`switch n { case 2: err := PASS(n, name); if err != nil { fmt.Println("case", err) }; default: fmt.Println("other") }`,
}

var valueReads = []string{
	`for i := range 3 { v, err := PASS(i, name); if err != nil { fmt.Println("read", err); continue }; fmt.Println(v) }`,
	`for i := range 3 { v, err := PASS(i, name); if err != nil { break }; fmt.Println(v) }`,
	`if v, err := PASS(n, name); err != nil { fmt.Println(err) } else { fmt.Println(v) }`,
	`if v, err := PASS(n, name); err == nil { fmt.Println(v) }`,
	`if _, err := PASS(n, name); err != nil { fmt.Println(err.Error() + "!") }`,
	`v, err := PASS(n, name); if err != nil { fmt.Println(err) } else { fmt.Println(v) }; fmt.Println("after")`,
	`v, err := PASS(n, name); if err == nil { fmt.Println(v) }; fmt.Println("after")`,
	`PASS(n, name); _, _ = PASS(n, name)`,
}

func errorTable(imports string, makers []errorBody) string {
	var b, calls strings.Builder
	b.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n" + imports + ")\n")
	for i, maker := range makers {
		fmt.Fprintf(&b, "\nfunc make%d(n int, name string) error {\nfmt.Println(\"made\", n)\n%s\n}\n", i, maker.alone)
		if maker.besideValue != "" {
			fmt.Fprintf(&b, "\nfunc value%d(n int, name string) (int, error) {\nfmt.Println(\"made\", n)\n%s\n}\n", i, maker.besideValue)
		}
		for _, kind := range []struct {
			name, result, maker string
			passes, reads       []string
		}{
			{"Error", "error", "make", errorPasses, errorReads},
			{"Value", "(int, error)", "value", valuePasses, valueReads},
		} {
			if kind.name == "Value" && maker.besideValue == "" {
				continue
			}
			for j, pass := range kind.passes {
				name := fmt.Sprintf("%s%d%d", kind.name, i, j)
				fmt.Fprintf(&b, "\nfunc pass%s(n int, name string) %s {\n%s\n}\n", name, kind.result, strings.ReplaceAll(pass, "MAKE", fmt.Sprint(kind.maker, i)))
				fmt.Fprintf(&b, "\nfunc read%s(n int, name string) {\nfmt.Println(%q, n)\n", name, name)
				for _, read := range kind.reads {
					fmt.Fprintf(&b, "{\n%s\n}\n", strings.ReplaceAll(read, "PASS", "pass"+name))
				}
				b.WriteString("}\n")
				fmt.Fprintf(&calls, "read%s(n, \"näme\")\n", name)
			}
		}
	}
	return b.String() + "\nfunc main() {\nfor n := range 4 {\n" + calls.String() + "}\n}\n"
}

func TestPlainReturnedErrors(t *testing.T) {
	matchesWithOneKindOfError(t, errorTable("", madeErrors()))
}

func TestPlainReturnedErrorsOfTheLibrary(t *testing.T) {
	source := errorTable("\t\"os\"\n\t\"strconv\"\n", libraryErrors)
	matchesWithOneKindOfError(t, strings.ReplaceAll(source, "len(text)", "len(text) > 0"))
}

func matchesWithOneKindOfError(t *testing.T, source string) {
	t.Helper()
	dir := filepath.Join(t.TempDir(), "p_table")
	if err := writeBelow(dir, "go.mod", []byte("module example.org/p_table\n\ngo 1.27\n")); err != nil {
		t.Fatal(err)
	}
	if err := writeBelow(dir, "main.go", []byte(source)); err != nil {
		t.Fatal(err)
	}
	out := filepath.Join(t.TempDir(), "out")
	if printed, err := printedBy(t, func() error {
		return writeProgram(dir, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(printed, err)
	}
	for file, text := range readTree(t, out) {
		if strings.Contains(text, "Failure") || strings.Contains(text, "Option<") {
			t.Errorf("%s has a second kind of error", file)
		}
	}
	plainProgramsMatchGo(t, map[string]string{"table": dir}, "dev")
}

var movedArguments = strings.NewReplacer(
	"(n, name)", "(list[0], spoken(name), list, texts)",
	"(n+1, name)", "(list[0]+1, spoken(name), list, texts)",
	"(i, name)", "(list[0]+i, spoken(name), list, texts)",
	"(i+n, name)", "(list[0]+i, spoken(name), list, texts)",
)

var movedMakers = []string{
	`return errors.New(texts[0] + spoken(name))`,
	`return fmt.Errorf("%s %d", texts[0], counted(n))`,
	`if list[0] > counted(1) { return errors.New(texts[0]) }; return nil`,
	`if text := texts[0]; text != "" { return errors.New(text) }; return nil`,
	`if text := texts[0]; n < 2 { return nil } else if text != spoken(name) { return fmt.Errorf("%s!", text) }; return errors.New("last")`,
	`switch list[0] { case counted(1): return nil; case counted(2): return errors.New("two") }; return errors.New("more")`,
}

var movedReads = []string{
	`fmt.Println(list[0], PASS(n, name) == nil)`,
	`fmt.Println(list[0], PASS(n, name) != nil, texts[0])`,
	`for i := 0; list[0] > i && PASS(i, name) == nil; i++ { fmt.Println(i) }`,
	`for i := 0; list[0] > counted(i); i++ { if err := PASS(i, name); err != nil { fmt.Println(err); break } }`,
	`if err := PASS(n, name); err != nil { fmt.Print(err, err, n, n > 1, name, n, "\n") }`,
	`if err := PASS(n, name); err != nil { fmt.Print(err, err, "\n") }`,
	`if err := PASS(n, name); err != nil { fmt.Fprint(os.Stderr, err, err, name, err, "\n") }`,
}

var movedPlaces = map[string]string{
	"alone":       `READ`,
	"a loop":      `for at := 0; at < counted(2); at++ { fmt.Println(at); READ }`,
	"a switch":    `switch list[0] { case counted(1): fmt.Println("one"); case counted(n): READ }`,
	"a case":      `switch { case list[0] > counted(9): fmt.Println("many"); default: READ }`,
	"an if":       `if text := texts[0]; text != spoken(name) { READ }`,
	"an else if":  `if list[0] > counted(9) { fmt.Println("many") } else READ`,
	"an else":     `if list[0] > counted(9) { fmt.Println("many") } else { READ }`,
	"its else if": `READ else if list[0] > counted(1) { fmt.Println("more") } else { fmt.Println("few") }`,
}

type errorCase struct{ name, functions, call string }

func movedErrors() []errorCase {
	var all []errorCase
	add := func(name, result, maker, pass string, reads ...string) {
		at := len(all)
		function := func(kind, results, body string) string {
			return fmt.Sprintf("\nfunc %s%d(n int, name string, list []int, texts []string) %s {\n%s\n}\n", kind, at, results, body)
		}
		body := fmt.Sprintf("fmt.Println(%q, n)\n", name)
		for _, read := range reads {
			body += "{\n" + movedArguments.Replace(strings.ReplaceAll(read, "PASS(", fmt.Sprintf("pass%d(", at))) + "\n}\n"
		}
		pass = movedArguments.Replace(strings.ReplaceAll(pass, "MAKE(", fmt.Sprintf("make%d(", at)))
		all = append(all, errorCase{name, function("make", result, maker) + function("pass", result, pass) + function("read", "", body), fmt.Sprintf("read%d(n, \"näme\", []int{n}, []string{\"näme\"})\n", at)})
	}
	const makesError = `if n > 1 { return errors.New("big " + name) }; return nil`
	const makesValue = `if n > 1 { return n, errors.New("big " + name) }; return n * 10, nil`
	for i, maker := range movedMakers {
		add(fmt.Sprint("error made ", i), "error", maker, `return MAKE(n, name)`, errorReads[0])
		maker = strings.NewReplacer("return nil", "return n, nil", "return errors", "return 0, errors", "return fmt", "return n, fmt").Replace(maker)
		add(fmt.Sprint("value made ", i), "(int, error)", maker, `return MAKE(n, name)`, valueReads[2])
	}
	for i, pass := range errorPasses {
		add(fmt.Sprint("error passed ", i), "error", makesError, pass, errorReads[0])
	}
	for i, pass := range valuePasses {
		add(fmt.Sprint("value passed ", i), "(int, error)", makesValue, pass, valueReads[2])
	}
	for _, place := range slices.Sorted(maps.Keys(movedPlaces)) {
		put := func(name, result, maker string, reads []string) {
			for i, read := range reads {
				if place == "an else if" && !strings.HasPrefix(read, "if ") || place == "its else if" && (strings.Contains(read, "else") || strings.HasPrefix(read, "for") || strings.HasPrefix(read, "switch") || !strings.HasSuffix(read, "}")) {
					continue
				}
				add(fmt.Sprint(name, " read ", i, " in ", place), result, maker, `return MAKE(n, name)`, strings.Replace(movedPlaces[place], "READ", read, 1))
			}
		}
		put("error", "error", makesError, slices.Concat(errorReads, movedReads))
		put("value", "(int, error)", makesValue, valueReads)
	}
	add("text from a header", "(string, error)", `if text := texts[0]; n > 1 { return text, nil }; return "", errors.New("none")`, `if text, err := MAKE(n, name); err != nil { return "", err } else { return text, nil }`, `if text, err := PASS(n, name); err != nil { fmt.Println(err) } else { fmt.Println(text) }`)
	return all
}

func errorProgram(cases []errorCase) string {
	var b, calls strings.Builder
	b.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"os\"\n)\n")
	b.WriteString("\nfunc first() error {\nreturn errors.New(\"first\")\n}\n")
	b.WriteString("\nfunc spoken(s string) string {\nfmt.Fprintln(os.Stderr, \"spoken\", s)\nfmt.Println(\"spoken\", s)\nreturn s + \"!\"\n}\n")
	b.WriteString("\nfunc counted(n int) int {\nfmt.Println(\"counted\", n)\nreturn n\n}\n")
	for _, one := range cases {
		b.WriteString(one.functions)
		calls.WriteString(one.call)
	}
	return b.String() + "\nfunc main() {\nif first() != nil { fmt.Println(\"first\") }\nfor n := range 4 {\n" + calls.String() + "}\n}\n"
}

func TestPlainErrorsBesideCallsThatRunFirst(t *testing.T) {
	cases := movedErrors()
	files := map[string]string{"go.mod": "module moved\n\ngo 1.27\n"}
	for i, one := range cases {
		files[fmt.Sprintf("case_%d/main.go", i)] = errorProgram([]errorCase{one})
	}
	loaded, err := packages.Load(loadConfig(packages.LoadAllSyntax, writeModule(t, files), runtime.GOOS+"/"+runtime.GOARCH, buildFlags{}), "./...")
	if err != nil {
		t.Fatal(err)
	}
	byPath := map[string]*packages.Package{}
	for _, p := range loaded {
		byPath[p.PkgPath] = p
	}
	kinds := map[string][]errorCase{}
	var refused []string
	for i, one := range cases {
		p := byPath[fmt.Sprintf("moved/case_%d", i)]
		if p == nil || len(p.Errors) > 0 {
			t.Fatal(one.name, p, files[fmt.Sprintf("case_%d/main.go", i)])
		}
		out := plain.Emit(p)
		if len(out.Refusals) > 0 {
			refused = append(refused, fmt.Sprint(one.name, ": ", out.Refusals[0].Reason))
			continue
		}
		kind := "box"
		for _, text := range out.Helpers {
			if strings.Contains(text, "Failure") {
				kind = "older"
			}
		}
		kinds[kind] = append(kinds[kind], one)
	}
	for _, one := range kinds["older"] {
		refused = append(refused, one.name+": it has the older form")
	}
	if !slices.Equal(refused, refusedMovedErrors) {
		t.Errorf("of %d, these aren't in the new form:\n%s", len(cases), strings.Join(refused, "\n"))
	}
	programs := map[string]string{}
	for kind, all := range kinds {
		programs[kind] = writeModule(t, map[string]string{"go.mod": "module example.org/p_" + kind + "\n\ngo 1.27\n", "main.go": errorProgram(all)})
	}
	plainProgramsMatchGo(t, programs, "dev")
}

var refusedMovedErrors []string

func returnedErrors() []holder {
	var all []holder
	for _, source := range []struct{ name, body string }{
		{"library", `if n == 1 { return os.Remove("nowhere/path") }; return nil`},
		{"program", `if n == 2 { return errors.New("own") }; return nil`},
		{"own type", `if n == 2 { return lost("own") }; return nil`},
		{"library and own type", `if n == 1 { return os.Remove("nowhere/path") }; if n == 2 { return lost("own") }; return nil`},
		{"library and program", `if n == 1 { return os.Remove("nowhere/path") }; if n == 2 { return errors.New("own") }; return nil`},
	} {
		function := "func check(n int) error { " + source.body + " }\n\n"
		for _, pass := range []struct{ name, body string }{
			{"direct", ""},
			{"passed on", "return check(n)"},
			{"checked first", "if err := check(n); err != nil { return err }; return nil"},
		} {
			program, call := function, "check(n)"
			if pass.body != "" {
				program += "func pass(n int) error { " + pass.body + " }\n\n"
				call = "pass(n)"
			}
			all = append(all, holder{name: source.name + " " + pass.name, program: program + "func main() {\n\tfor n := range 3 {\n\t\tBODY\n\t}\n}", value: call})
		}
	}
	return all
}

var returnedErrorUses = []heldUse{
	{"test", `fmt.Println(VALUE == nil)`},
	{"print", `if err := VALUE; err != nil { fmt.Println(err) }`},
	{"read text", `err := VALUE; if err != nil { fmt.Println(err.Error()) } else { fmt.Println("ok") }`},
	{"switch", `switch VALUE { case nil: fmt.Println("ok"); default: fmt.Println("bad") }`},
	{"discard", `VALUE; fmt.Println("after")`},
}
