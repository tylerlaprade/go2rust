package main

import "testing"

func TestPlainRowsDisplay(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/display\n\ngo 1.27\n",
		"table/table.go": rowsModule + `
func (l Lights) String() string {return fmt.Sprintf("lights %d",len(l))}`,
		"main.go": `package main
import ("fmt";"example.org/display/table")
func main(){
    r:=table.New(3)
    fmt.Print(r)
    fmt.Println(r.String())
}`,
	})
	plainProgramsMatchGo(t, map[string]string{"display": src}, "dev")
}
