package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestLongBlocksAreFormattedAsTheyWereWhole(t *testing.T) {
	dir := t.TempDir()
	config := filepath.Join(dir, "rustfmt.toml")
	if err := os.WriteFile(config, []byte("newline_style = \"Unix\"\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	format := func(text string) (string, error) {
		return formatText(rustFormatter().path, dir, text, []string{"--edition", "2021", "--config-path", config})
	}
	for name, text := range map[string]string{
		"assignments": "fn f() {\ng().store({ let mut a = [0u8; 9]; \n// Block 0\na[0]=1;\n a[1]=2;\n\n\n// Block 1\na[2] = 3; // three\na[3]=4;\n/* five */\na[4]=5;\na[5]=6;\na[6]=7;\n a });\n}\n",
		"nested":      "fn f() {\na();\nb();\nlet c = || {\nd();\ne();\n'x: loop {\ng();\nh();\ni();\nj();\nbreak 'x;\n}\nk();\nl();\n};\nm();\nn();\no();\n}\n",
		"branches":    "fn f() {\nif a { b(); }\nif c { d(); }\nelse { e(); }\nif g { h(); }\nmatch i {\n1 => { j(); }\n2 => { k(); }\n3 => { l(); }\n_ => {}\n}\nfor m in n { o(); }\n{\np();\n}\nif q { r(); }\nif s { t(); }\n}\n",
		"macros":      "fn f() { a(); }\nmethods! {\n  one a() => { b() };\n  two c() => { d() };\n  one e() => { f() };\n  two g() => { h() };\n  one i() => { j() };\n}\n",
		"items":       "fn f() { a(); }\nimpl T {\npub fn a(&self) { b(); }\nconst C: i32=1;\npub fn c(&self) { d(); }\nconst D: i32=2;\nconst E: i32=3;\nconst F: i32=4;\n}\n",
		"wide calls":  "fn f() {\na();\nb();\nif c {\nif d {\na();\nb();\nlong_name(first_argument_of_the_call, second_argument_of_the_call, third_argument, fourth);\nlong_name(first_argument_of_the_call, second_argument_of_the_call, third_argument, fifth_);\nc();\nd();\n}\n}\n}\n",
	} {
		t.Run(name, func(t *testing.T) {
			whole, err := format(text)
			if err != nil {
				t.Fatal(err)
			}
			short, pieces := takeLongRuns(text, 2)
			if inBlocks := name != "macros" && name != "items"; (len(pieces) > 0) != inBlocks {
				t.Fatalf("took %d pieces from\n%s", len(pieces), text)
			}
			got, err := format(short)
			if err != nil {
				t.Fatal(err)
			}
			if got, err = putLongRunsBack(got, pieces, format); err != nil {
				t.Fatal(err)
			}
			if got != whole {
				t.Errorf("in pieces:\n%s\nwhole:\n%s", got, whole)
			}
		})
	}
}

func TestALongTableAndALongFunctionAreFormatted(t *testing.T) {
	var program strings.Builder
	program.WriteString("package main\n\nvar table = [20000]uint16{\n")
	for i := range 9000 {
		fmt.Fprintf(&program, "\t%d: %d,\n", 2*i, i%1000+1)
	}
	program.WriteString("}\n\nfunc main() {\n\tn := 0\n")
	for i := range 9000 {
		fmt.Fprintf(&program, "\tn += %d\n", i)
	}
	program.WriteString("\tprintln(n, table[8])\n}\n")
	dir := t.TempDir()
	for name, text := range map[string]string{"go.mod": "module long\n\ngo 1.27\n", "main.go": program.String()} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	out := filepath.Join(dir, "out")
	if err := run(dir, out, "", filepath.Join(dir, "cache"), []string{"linux/amd64"}); err != nil {
		t.Fatal(err)
	}
	b, err := os.ReadFile(filepath.Join(out, "main_go.rs"))
	if err != nil {
		t.Fatal(err)
	}
	statements := 0
	for i, line := range strings.Split(string(b), "\n") {
		code := strings.TrimLeft(line, " ")
		if strings.Contains(code, "go2rust_piece") {
			t.Fatalf("line %d is %q", i+1, line)
		}
		if strings.HasSuffix(code, ";") {
			statements++
			if indent := len(line) - len(code); indent%4 != 0 || indent == 0 && !strings.HasPrefix(code, "use ") && !strings.HasPrefix(code, "pub static ") {
				t.Fatalf("line %d is not formatted: %q", i+1, line)
			}
		}
	}
	if statements < 18000 {
		t.Errorf("the Rust has %d statements", statements)
	}
	if _, index := readSourcesIndex(out); !index["main_go.rs"].holds(out, "main_go.rs") {
		t.Error("the file is not recorded as complete, so the next translation writes it again")
	}
}
