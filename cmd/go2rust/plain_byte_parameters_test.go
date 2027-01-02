package main

import "testing"

func TestPlainInputBytesAcrossPackages(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/lines\n\ngo 1.27\n",
		"main.go": `package main
import ("fmt";"io";"os";"example.org/lines/report")
func main(){
    data,err:=io.ReadAll(os.Stdin)
    if err!=nil{fmt.Println(err);return}
    count,err:=report.Count(string(data))
    if err!=nil{fmt.Println(err);return}
    fmt.Println(count, len(data))
    more,err:=report.Count("λ")
    if err!=nil{fmt.Println(err);return}
    fmt.Println(more)
}`,
		"report/report.go": `package report
import ("fmt";"strings")
func Count(text string)(int,error) {
    lines:=strings.Split(text,"\n")
    count:=0
    for i,line:=range lines {
        if line=="" || line[0]=='!' {continue}
        fmt.Println(i,len(line),line[0])
        for _,letter:=range line {
            fmt.Println(letter)
            count++
        }
    }
    if count==0{return 0,fmt.Errorf("empty")}
    return count,nil
}`,
	})
	comparePlain(t, map[string]string{"lines": src}, []plainInput{{}, {stdin: "!ignore\n\nλ\n\xffY\r\n\xe2\x82"}, {stdin: "a\x00b\n\xf0\x90\x80"}}, "dev", "release")
}

func TestPlainCargoTargets(t *testing.T) {
	for _, pkg := range []string{"lib", "bin"} {
		t.Run(pkg, func(t *testing.T) {
			src := writeModule(t, map[string]string{
				"go.mod": "module example.org/command\n\ngo 1.27\n",
				"main.go": `package main
import ("io";"os";"example.org/command/` + pkg + `")
func main(){
    data,err:=io.ReadAll(os.Stdin)
    if err!=nil{return}
    ` + pkg + `.Show(string(data))
}`,
				pkg + "/show.go": "package " + pkg + "\n" + `import "fmt"
func Show(s string){fmt.Println(len(s),s)}`,
			})
			comparePlain(t, map[string]string{"command": src}, []plainInput{{stdin: "λ\xff"}}, "dev")
		})
	}
}
