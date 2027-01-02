package main

import "testing"

const rowsModule = `package table
import "fmt"
type Lights [][]bool
func (l Lights) On(i,j int) bool {return l[i][j]}
func (l Lights) Set(i,j int, value bool) {l[i][j]=value}
func (l Lights) Height() int {return len(l)}
func (l Lights) Width() int {return len(l[0])}
func (l Lights) Next() Lights {out:=New(l.Height());return out}
func New(n int) Lights {r:=make(Lights,n);return r}
func Open(n int)(Lights,error){
    if n<0 {return nil,fmt.Errorf("negative %d",n)}
    r:=New(n)
    return r,nil
}`

func TestPlainNamedRows(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":         "module example.org/rows\n\ngo 1.27\n",
		"table/table.go": rowsModule,
		"main.go": `package main
import ("fmt";"example.org/rows/table")
func main(){
    for n:=-1;n<3;n++ {
        r,err:=table.Open(n)
        if err!=nil {fmt.Println(err);continue}
        fmt.Println(r.Height())
        r=r.Next()
        if r.Height()>0 {fmt.Println(r.Width())}
    }
}`,
	})
	plainProgramsMatchGo(t, map[string]string{"rows": src}, "dev", "release")
}
