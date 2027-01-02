package main

import "testing"

func TestPlainReadAll(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/readall\n\ngo 1.27\n",
		"main.go": `package main
import ("fmt";"io";"log";"os")
func main(){
    log.SetFlags(0)
    data,err:=io.ReadAll(os.Stdin)
    if err!=nil{log.Fatalf("input: %s",err)}
    fmt.Println(len(data))
}`,
	})
	comparePlain(t, map[string]string{"readall": src}, []plainInput{{}, {stdin: "λ\xff\x00\n"}}, "dev", "release")
}
