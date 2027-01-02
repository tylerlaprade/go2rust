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
