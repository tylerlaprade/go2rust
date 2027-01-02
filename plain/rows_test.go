package plain

import (
	"strings"
	"testing"
)

const cells = `package main
type Cells [][]bool
func (c Cells) At(y,x int) bool { return c[y][x] }
func (c Cells) Set(y,x int, value bool) { c[y][x] = value }
func (c Cells) Size() int { return len(c) }
func fresh(n int) Cells { c:=make(Cells,n); return c }
func (c Cells) Next() Cells { other:=fresh(c.Size()); return other }
`

func TestNamedRows(t *testing.T) {
	out := Emit(checked(t, cells+`func main(){ c:=fresh(0); c=c.Next(); if c.Size()>0 {c.Set(0,0,true); println(c.At(0,0))} }`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	rust := onOneLine(rendered(out))
	for _, part := range []string{"struct Cells(Vec<Vec<bool>>);", "fn at(&self,", "fn set(&mut self,", "fn next(&self)", "self.0[", "let mut c", "c = c.next();"} {
		if !strings.Contains(rust, part) {
			t.Errorf("missing %s in %s", part, rust)
		}
	}
	if strings.Contains(rust, ".clone()") {
		t.Error(rust)
	}
}

func TestRowWriteReadingTheSameOwner(t *testing.T) {
	for _, name := range rustsOnValues {
		method := "func (c Cells) " + name + "(x bool){c[0][0]=x}\n"
		body := "func main(){c:=fresh(1);c." + name + "(!c[0][0])}"
		if len(Emit(checked(t, cells+method+body)).Refusals) == 0 {
			t.Errorf("accepted %s", name)
		}
	}
}

func TestNamedRowAliases(t *testing.T) {
	for _, body := range []string{
		"b:=c;println(b.Size())",
		"r:=c[0];println(r[0])",
		"r:=c[0][:];println(r[0])",
		"for _,r:=range c{c.Set(0,0,true);println(r[0])}",
		"get:=c.At;println(get(0,0))",
		"s:=struct{v Cells}{c};println(s.v.Size())",
		"b:=fresh(1);c,b=b,c;println(b.Size())",
		"c,c[0][0]=fresh(1),true",
		"defer c.Set(0,0,true)",
		"go c.Set(0,0,true)",
		"func(){c.Set(0,0,true)}()",
		"println(c==nil)",
		"println(cap(c))",
		"c.Set(0,0,c.At(0,0))",
		"Cells.Set(c,0,0,true)",
		"var b [][]bool=c;println(len(b))",
	} {
		if len(Emit(checked(t, cells+"func main(){c:=fresh(1);"+body+"}")).Refusals) == 0 {
			t.Errorf("accepted %s", body)
		}
	}
	for _, source := range []string{
		"func (c Cells) Identity() Cells {return c}",
		"func (c Cells) Replace() {c=fresh(0)}",
		"func (c Cells) Change() {c.Set(0,0,true)}",
		"func (c Cells) Bad(i int){c[i+1][0]=true}",
		"func take(c Cells) bool {return c.At(0,0)}",
		"func cycle() Cells {c:=cycle();return c}",
		"var kept Cells",
		"func missing() Cells {return nil}",
		"func ignore(Cells){}",
		"func tail() (int, Cells){return 0,nil}",
		"type Alias = Cells",
		"func (c Cells) Skip(){var row []bool; row=c[0]; println(row[0])}",
	} {
		if len(Emit(checked(t, cells+source+"\nfunc main(){}")).Refusals) == 0 {
			t.Errorf("accepted %s", source)
		}
	}
}

func TestNamedRowsFilled(t *testing.T) {
	const grow = "var c Cells;for range 2{var r []bool;r=append(r,false);"
	for _, body := range []string{
		grow + "c=append(c,r)};println(c.Size())",
		"c:=fresh(2);for i:=range c{c[i]=make([]bool,1)};println(c[0][0])",
	} {
		out := Emit(checked(t, cells+"func main(){"+body+"}"))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", body, out.Refusals)
		} else if strings.Contains(rendered(out), ".clone()") {
			t.Error(rendered(out))
		}
	}
	for _, body := range []string{
		grow + "defer inspect(r);c=append(c,r)}",
		grow + "c=append(c,r);c=append(c,r)}",
		grow + "c=append(c,r);inspect(r)}",
		grow + "s:=r;c=append(c,s)}",
		grow + "for range 2{c=append(c,r)}}",
		grow + "if true {c=append(c,r)}}",
		"var c Cells;r:=make([]bool,0,1); c=append(c,append(r,false));r=append(r,true)",
		"var c Cells;var r []bool;for range 2{r=append(r,true);c=append(c,r)}",
		"c:=fresh(2);for i:=range c{c[i]=c[0]}",
		"c:=fresh(2);for i:=range c{c[i+1]=make([]bool,1)}",
		"c:=fresh(2);for i:=range c{i=0;c[i]=make([]bool,1)}",
	} {
		out := Emit(checked(t, cells+"func inspect(r []bool){println(r[0])}\nfunc main(){"+body+";println(c.Size())}"))
		if len(out.Refusals) == 0 {
			t.Errorf("accepted %s", body)
		}
	}
}

func TestRowsDisplayNeedsAStringMethod(t *testing.T) {
	const source = `package main
import "fmt"
type Lights [][]bool
func main(){var a Lights;fmt.Print(a)}
`
	for _, decl := range []string{
		"func(a Lights)String()string{return fmt.Sprintf(\"%t\",a[0][0])}",
		"func(a Lights)String()string{panic(\"fail\")}",
		"func(a Lights)String()string{n:=3;n/=len(a);return fmt.Sprintf(\"%d\",n)}",
	} {
		if out := Emit(checked(t, source+decl)); len(out.Refusals) != 0 {
			t.Errorf("%s: %v", decl, out.Refusals)
		}
	}
	for _, decl := range []string{
		"func(a Lights)String(i int)string{return \"x\"}",
		"func(a Lights)String()string{return \"x\"};func(a Lights)Error()string{return \"bad\"}",
	} {
		if len(Emit(checked(t, source+decl)).Refusals) == 0 {
			t.Errorf("accepted %s", decl)
		}
	}
}
