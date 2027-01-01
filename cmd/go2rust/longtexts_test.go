package main

import (
	"strings"
	"testing"
)

func TestStatementsWithLongTextsAreLaidOut(t *testing.T) {
	long := `"` + strings.Repeat("a text too long for a line ", 5) + `"`
	style := []string{"--edition", "2024", "--config", "newline_style=Unix"}
	dir := t.TempDir()
	format := func(text string) (string, error) { return formatText(rustFormatter().path, dir, text, style) }
	for _, test := range []struct{ name, rust, want string }{
		{"a record", `let n=Note{text:` + long + `.to_string(),size:2};`, "    let n = Note {\n        text: " + long + ".to_string(),\n        size: 2,\n    };\n"},
		{"a list", `let l=vec![` + long + `.to_string(),"b".to_string()];`, "    let l = vec![\n        " + long + ".to_string(),\n        \"b\".to_string(),\n    ];\n"},
		{"a quote in a letter", `let q='"';let l=vec![` + long + `.to_string(),"b".to_string()];`, "    let q = '\"';\n    let l = vec![\n        " + long + ".to_string(),\n        \"b\".to_string(),\n    ];\n"},
		{"a quote in a comment", "// one \" here\nlet n=Note{text:" + long + ".to_string(),size:2};", "    // one \" here\n    let n = Note {\n        text: " + long + ".to_string(),\n        size: 2,\n    };\n"},
		{"a raw text before it", `f(r#"a"b"#,r"\");let n=Note{text:` + long + `.to_string(),size:2};`, "    f(r#\"a\"b\"#, r\"\\\");\n    let n = Note {\n        text: " + long + ".to_string(),\n        size: 2,\n    };\n"},
		{"a raw text too long", `let n=Note{text:r#` + long + `#.to_string(),size:2};`, "    let n = Note {\n        text: r#" + long + "#.to_string(),\n        size: 2,\n    };\n"},
		{"short texts", `let n=Note{text:"a".to_string(),size:2};`, "    let n = Note {\n        text: \"a\".to_string(),\n        size: 2,\n    };\n"},
	} {
		t.Run(test.name, func(t *testing.T) {
			got, err := formatAroundLongTexts("fn f() {\n"+test.rust+"\n}\n", format)
			if err != nil {
				t.Fatal(err)
			}
			if want := "fn f() {\n" + test.want + "}\n"; got != want {
				t.Errorf("got\n%s\nwant\n%s", got, want)
			}
			if again, err := format(got); err != nil || again != got {
				t.Errorf("rustfmt changes it to\n%s\n%v", again, err)
			}
		})
	}
}
