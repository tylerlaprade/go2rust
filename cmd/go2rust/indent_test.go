package main

import "testing"

func TestIndented(t *testing.T) {
	for _, test := range []struct{ name, rust, want string }{
		{"a struct literal in a call", "fn f() {\nerr.store(of(E {\nat: P {\nline: 1,\n},\ntext: \"a\".into(),\n}));\nreturn;\n}\n",
			"fn f() {\n    err.store(of(E {\n        at: P {\n            line: 1,\n        },\n        text: \"a\".into(),\n    }));\n    return;\n}\n"},
		{"indentation that is there already", "fn f() {\n        g();\n  }\n", "fn f() {\n    g();\n}\n"},
		{"brackets in text and comments", "f(\n\"(\",\n')',\n// ]\n1);\nx\n", "f(\n    \"(\",\n    ')',\n    // ]\n    1);\nx\n"},
		{"lines of a string", "f(r\"a\n{\n\", \"b\\\n  c\",\n1)", "f(r\"a\n{\n\", \"b\\\n  c\",\n    1)"},
		{"a branch between blocks", "if a {\nb\n} else {\nc\n}", "if a {\n    b\n} else {\n    c\n}"},
	} {
		if got := indented(test.rust); got != test.want {
			t.Errorf("%s:\n%s\nwant\n%s", test.name, got, test.want)
		}
	}
}
