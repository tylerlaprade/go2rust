package main

import "testing"

func TestPlainIntegerFormat(t *testing.T) {
	dir := writeModule(t, map[string]string{
		"go.mod": "module example.org/integer\n\ngo 1.27\n",
		"main.go": `package main
import ("os"; "fmt")
func main(){
    for i:=range []string{"a","b"}{fmt.Fprintf(os.Stderr,"invalid %s\n",i)}
    fmt.Println(fmt.Sprintf("%s %s %s",int32(-1),uint64(1<<63),byte(3)))
}`,
	})
	plainProgramsMatchGo(t, map[string]string{"integer": dir}, "dev")
}
