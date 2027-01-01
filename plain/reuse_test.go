package plain

import (
	"go/format"
	"strings"
	"testing"
)

func reusing(body string) string {
	return "package main\nimport (\"fmt\";\"os\")\nfunc main(){" + body + "}"
}

func TestAnErrorThatIsReusedIsItsOwnEachTime(t *testing.T) {
	first := `a,err:=os.Create("a");if err!=nil{fmt.Println(err);return};defer a.Close();`
	second := `b,err:=os.Create("b");if err!=nil{fmt.Println(err);return};defer b.Close();`
	writes := `_,err=a.WriteString("x");if err!=nil{fmt.Println(err)};`
	for _, body := range []string{first + second, first + writes, first + second + writes + writes, `var n int;_=n;` + first + `{` + writes + `}`} {
		if out := Emit(checked(t, reusing(body))); len(out.Refusals) > 0 {
			t.Errorf("%s: %v", body, out.Refusals)
		}
	}
	for _, body := range []string{
		first + second + `fmt.Println(err)`,
		first + `b,err:=os.Create("b");fmt.Println("made");if err!=nil{fmt.Println(err);return};defer b.Close()`,
		first + writes + `if err!=nil{fmt.Println(err)}`,
		first + `if _,err=a.WriteString("x");err!=nil{fmt.Println(err)}`,
		first + `_,err=a.WriteString("x");if err!=nil{_,err=a.WriteString("y");if err!=nil{fmt.Println(err)}}`,
		first + `_,err=a.WriteString("x");if err!=nil{_,err=a.WriteString("y");if err!=nil{return}};fmt.Println(err,err)`,
		`var err error;` + `_,err=os.Create("a");if err!=nil{fmt.Println(err)}`,
	} {
		if out := Emit(checked(t, reusing(body))); len(out.Refusals) == 0 {
			t.Errorf("accepted %s", body)
		}
		if j := inspect(checked(t, reusing(body))); len(j.restores) > 0 {
			t.Errorf("changed %s", body)
		}
	}
}

func TestARefusedProgramIsLeftAsItWas(t *testing.T) {
	p := checked(t, reusing(`a,err:=os.Create("a");if err!=nil{fmt.Println(err);return};defer a.Close();if err!=nil{return};if err!=nil{fmt.Println(err)};_,err=a.WriteString("x");if err!=nil{fmt.Println(err)};fmt.Println(os.Getpid())`))
	written := func() string {
		var b strings.Builder
		if err := format.Node(&b, p.Fset, p.Syntax[0]); err != nil {
			t.Fatal(err)
		}
		return b.String()
	}
	source, defs, uses := written(), len(p.TypesInfo.Defs), len(p.TypesInfo.Uses)
	if out := Emit(p); len(out.Refusals) == 0 {
		t.Fatal("accepted")
	}
	if written() != source || len(p.TypesInfo.Defs) != defs || len(p.TypesInfo.Uses) != uses {
		t.Errorf("changed to %s", written())
	}
}

func TestATestThatIsNeverTrueIsLeftOut(t *testing.T) {
	open := `a,err:=os.Create("a");if err!=nil{fmt.Println(err);return};defer a.Close();`
	again := `if err!=nil{fmt.Println("never");return};`
	for _, body := range []string{open + `a.WriteString("x");` + again, open + again + again} {
		out := Emit(checked(t, reusing(body)))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", body, out.Refusals)
			continue
		}
		if len(out.LeftOut) == 0 || !strings.Contains(out.LeftOut[0].Reason, "never true") {
			t.Errorf("%s: said %v", body, out.LeftOut)
		}
		for _, file := range out.Files {
			if strings.Contains(file.Rust, "never") {
				t.Errorf("%s: kept in %s", body, file.Rust)
			}
		}
	}
	for name, body := range map[string]string{
		"goes on after the first test": `a,err:=os.Create("a");if err!=nil{fmt.Println(err)};a.WriteString("x");` + again,
		"has an else":                  open + `if err!=nil{fmt.Println("never")}else{fmt.Println("always")};`,
		"assigned in between":          open + `if len(os.Args)>1{_,err=a.WriteString("x")};` + again,
		"assigned by a closure":        open + `f:=func(){_,err=a.WriteString("x");if err!=nil{fmt.Println(err)}};_,err=a.WriteString("y");if err!=nil{return};f();` + again,
		"reached by a jump":            open + `again:fmt.Println("x");` + again + `_,err=a.WriteString("y");if err!=nil{goto again}`,
	} {
		if out := Emit(checked(t, reusing(body))); len(out.Refusals) == 0 {
			t.Errorf("accepted one that %s", name)
		}
		if j := inspect(checked(t, reusing(body))); len(j.leftOut) > 0 {
			t.Errorf("left out one that %s", name)
		}
	}
}
