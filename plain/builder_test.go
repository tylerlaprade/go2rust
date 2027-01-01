package plain

import (
	"go/format"
	"strings"
	"testing"
)

func building(declarations, body string) string {
	return "package main\nimport (\"fmt\";\"strings\")\n" + declarations + "\nfunc main(){fmt.Println(strings.TrimSpace(\" a\"));" + body + "}"
}

func TestALocalBuilderIsAString(t *testing.T) {
	for _, c := range []struct{ body, rust string }{
		{`var b strings.Builder;b.WriteString("a");fmt.Println(b.String())`, `b += "a";`},
		{`b:=strings.Builder{};b.WriteByte('a');fmt.Println(b.String())`, `b += "a";`},
		{`var b strings.Builder=strings.Builder{};b.WriteRune('λ');fmt.Println(b.String())`, `b += "λ";`},
		{`var b strings.Builder;b.WriteString("a");b.Reset();fmt.Println(b.String())`, `b = String::new();`},
		{`var b strings.Builder;for i:=range 3{fmt.Fprintf(&b,"%d;",i)};fmt.Println(b.String())`, `b += &format!("{i};");`},
		{`var b strings.Builder;b.WriteString("a");b.WriteString(b.String());fmt.Println(b.String())`, "b"},
	} {
		out := Emit(checked(t, building("", c.body)))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", c.body, out.Refusals)
			continue
		}
		var rust strings.Builder
		for _, f := range out.Files {
			rust.WriteString(f.Rust)
		}
		if !strings.Contains(rust.String(), c.rust) {
			t.Errorf("%s: no %q in\n%s", c.body, c.rust, &rust)
		}
	}
}

func TestOtherBuildersAreRefusedAndKept(t *testing.T) {
	for _, c := range []struct{ declarations, body string }{
		{"", `var b strings.Builder;f:=func(){b.WriteString("a")};f();fmt.Println(b.String())`},
		{"", `var b strings.Builder;b.WriteString("a");c:=&b;fmt.Println(c.String())`},
		{"", `var b strings.Builder;b.WriteString("a");n,_:=b.WriteString(b.String());fmt.Println(n)`},
		{"", `var b strings.Builder;b.WriteByte(200);fmt.Println(b.String())`},
		{"", `var b strings.Builder;r:='a';b.WriteRune(r);fmt.Println(b.String())`},
		{"", `var b strings.Builder;b.Grow(4);fmt.Println(b.String())`},
		{"", `var b strings.Builder;c:=b;fmt.Println(c.String(),b.String())`},
		{`func add(b *strings.Builder){b.WriteString("a")}`, `var b strings.Builder;add(&b);fmt.Println(b.String())`},
		{`var b strings.Builder`, `b.WriteString("a");fmt.Println(b.String())`},
	} {
		src := building(c.declarations, c.body)
		if out := Emit(checked(t, src)); len(out.Refusals) == 0 {
			t.Errorf("accepted %s %s", c.declarations, c.body)
		}
		if j := inspect(checked(t, src)); len(j.restores) > 0 {
			t.Errorf("changed %s %s", c.declarations, c.body)
		}
	}
}

func TestARefusedProgramKeepsItsBuilder(t *testing.T) {
	p := checked(t, building("", `var b strings.Builder;b.WriteString("a");b.WriteString(b.String());b.WriteString(strings.Repeat(b.String(),2));fmt.Fprintf(&b,"%s",b.String());c:=strings.Builder{};c.WriteString(b.String());b.Reset();fmt.Println(c.String(),strings.Count("a","a"))`))
	written := func() string {
		var text strings.Builder
		if err := format.Node(&text, p.Fset, p.Syntax[0]); err != nil {
			t.Fatal(err)
		}
		return text.String()
	}
	before := written()
	if j := inspect(p); len(j.restores) == 0 {
		t.Fatal("the builders were not changed at all")
	} else if written() == before {
		t.Fatal("the builders are still there")
	} else {
		for i := len(j.restores) - 1; i >= 0; i-- {
			j.restores[i]()
		}
	}
	if after := written(); after != before {
		t.Errorf("before:\n%s\nafter:\n%s", before, after)
	}
	if out := Emit(p); len(out.Refusals) == 0 {
		t.Error("accepted a program that it has no rule for")
	}
	if after := written(); after != before {
		t.Errorf("after Emit:\n%s", after)
	}
}

func TestParenthesizedBuilder(t *testing.T) {
	for _, code := range []string{`var b=(strings.Builder{});b.WriteString("hey")`, `var b strings.Builder;(fmt.Fprintf)(&b,"%s","hey")`} {
		t.Run(code, func(t *testing.T) {
			writes(t, "func main(){"+code+";fmt.Println(b.String())}", `b +=`)
		})
	}
}
