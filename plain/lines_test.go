package plain

import (
	"strings"
	"testing"
)

func TestATextWrittenOnSeveralLinesStaysOnThem(t *testing.T) {
	for _, test := range []struct{ name, text, want string }{
		{"plain", "a\nb", "\"a\nb\""},
		{"ends its line", "a\nb\n", "\"a\nb\n\""},
		{"one line", "a\n", `"a\n"`},
		{"a tab", "a\n\tb", "\"a\n\tb\""},
		{"a quote", "a\n\"b", "r#\"a\n\"b\"#"},
		{"a quote and a hash", "a\n\"#b", "r##\"a\n\"#b\"##"},
		{"a backslash", "a\n\\b", "r\"a\n\\b\""},
		{"a character nobody sees", "a\n\u200bb", `"a\n\u{200b}b"`},
		{"a space that doesn't break", "a\n\u00a0b", "\"a\\n\u00a0b\""},
		{"a line that ends in a space", "a \nb", `"a \nb"`},
		{"a line that ends in a tab", "a\n\"b\t\nc", `"a\n\"b\t\nc"`},
		{"ends in a space", "a\nb ", "\"a\nb \""},
	} {
		t.Run(test.name, func(t *testing.T) {
			if got := linesLiteral(test.text); got != test.want {
				t.Errorf("got %s, want %s", got, test.want)
			}
		})
	}
	for _, test := range []struct{ name, body, want string }{
		{"quoted in Go", `fmt.Println("a\nb",n)`, `println!("a\nb {n}")`},
		{"printed", "fmt.Println(`a\nb`,n)", "println!(\"a\nb {n}\")"},
		{"a format", "fmt.Printf(`{%d\n\"b\n`,n)", "println!(r#\"{{{n}\n\"b\"#)"},
		{"kept", "s:=`a\nb`;s+=\"c\";fmt.Println(s,n)", "= \"a\nb\".to_string()"},
		{"lines that end as Windows ends them", "fmt.Println(`a\r\nb`,n)", "println!(\"a\nb {n}\")"},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, "package main\nimport \"fmt\"\nfunc show(n int){\n"+test.body+"\n}\nfunc main(){show(1)}"))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			if got := out.Files[0].Rust; !strings.Contains(got, test.want) {
				t.Errorf("want %q in %s", test.want, got)
			}
		})
	}
}
