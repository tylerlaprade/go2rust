package main

import "testing"

func TestPlainTextBytes(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/bytes\n\ngo 1.27\n",
		"main.go": `package main
import ("strings";"bufio"; "fmt"; "os"; "example.org/bytes/words")
func main() {
    words.Show("λa")
    fmt.Println(words.Make("λ")[1],strings.TrimSpace(" a ")[0])
    fmt.Println(strings.TrimPrefix("ba","b")[0],strings.TrimSuffix("ab","b")[0],strings.ReplaceAll("x","x","a")[0])
    s:=bufio.NewScanner(os.Stdin)
    for s.Scan() {
        line:=s.Text()
        fmt.Println(line, strings.TrimSpace(" s "))
        if line=="" || line[0]=='!' {continue}
        fmt.Println(len(line), (line)[0], (line+"!")[len(line)], line[1:][0])
    }
}`,
		"words/words.go": `package words
import "fmt"
type Name string
func Make(s string)Name{return Name(s)}
func (n Name) First() byte {return n[0]}
func index() uint64 {fmt.Println("index");return 1}
func Show(s string) {
    k:=Name(s)
    fmt.Println(k.First(),s[index()],("x"+s)[2])
    for i:=0;i<len(s);i++ {fmt.Println(s[i])}
}`,
	})
	comparePlain(t, map[string]string{"bytes": src}, []plainInput{{stdin: "\n!x\nλ\n\xffY\r\n"}}, "dev", "release")
}
