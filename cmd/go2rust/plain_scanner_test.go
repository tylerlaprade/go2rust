package main

import (
	"strings"
	"testing"
)

func TestPlainScannerInPackage(t *testing.T) {
	dir := writeModule(t, map[string]string{
		"go.mod": "module example.org/read\n\ngo 1.27\n",
		"main.go": `package main
import "example.org/read/input"
func main(){input.Read()}`,
		"input/input.go": `package input
import ("bufio"; "os"; "fmt")
func Read(){
    s:=bufio.NewScanner(os.Stdin)
    for s.Scan(){fmt.Println(s.Text())}
    if err:=s.Err();err!=nil{fmt.Fprintln(os.Stderr,err); os.Exit(1)}
}`,
	})
	comparePlain(t, map[string]string{"scan": dir}, []plainInput{{stdin: "a\r\n\xff\nb"}, {stdin: strings.Repeat("a", 65536) + "\n"}, {}}, "dev")
}
