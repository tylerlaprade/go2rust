package main

import "testing"

func TestPlainFreshLists(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/pair\n\ngo 1.27\n",
		"main.go": `package main
import ("fmt"; "example.org/pair/lists")
func main(){
    for i:=range 3 {
        x,y:=lists.Pair(i)
        if len(x)>0 {x[0]=7}
        fmt.Println(len(x),len(y),y[0])
    }
}`,
		"lists/lists.go": `package lists
func Pair(n int)([]int, []int){
    var x []int
    y:=[]int{1}
    if n==0{return x,y}
    x=append(x,n)
    return x,y
}`,
	})
	plainProgramsMatchGo(t, map[string]string{"pair": src}, "dev")
}

func TestPlainReturnedPairs(t *testing.T) {
	const pair = "func pair()([]int,[]int){var a []int; b:=[]int{1}; return a,b}\n"
	for name, body := range map[string]string{
		"reverse": `func f()([]int,[]int){a,b:=pair();return b,a}
func main(){x,_:=f();println(len(x))}`,
		"call": `func size(b []int)int{println("called");return len(b)}
func f()(int,int){a,b:=pair();return len(a),size(b)}
func main(){x,y:=f();println(x,y)}`,
	} {
		t.Run(name, func(t *testing.T) {
			src := writeModule(t, map[string]string{"go.mod": "module example.org/" + name + "\n\ngo 1.27\n", "main.go": "package main\n" + pair + body})
			plainProgramsMatchGo(t, map[string]string{name: src}, "dev")
		})
	}
}

func TestPlainSavedLines(t *testing.T) {
	const saved = "var a []string;for s.Scan(){a=append(a,s.Text())};"
	for name, body := range map[string]string{
		"kept":      `var a []string;for s.Scan(){x:=s.Text();a=append(a,x);println(len(x))};println(len(a))`,
		"borrowed":  `var a []string;for s.Scan(){x:=s.Text();y:=x;a=append(a,x);println(len(y))};println(len(a))`,
		"step":      `x:="";for ;s.Scan();println(len(x)){x:=s.Text();println(len(x))}`,
		"continued": `line:=0;for ;s.Scan();line++{Line:=s.Text();println(len(Line));continue};println(line)`,
		"twice":     saved + `for _,x:=range a{println(len(x+x))}`,
		"suffix":    saved + `for _,x:=range a{println(len(x+"!"))}`,
	} {
		t.Run(name, func(t *testing.T) {
			src := writeModule(t, map[string]string{"go.mod": "module example.org/" + name + "\n\ngo 1.27\n", "main.go": `package main
import ("bufio";"os")
func main(){s:=bufio.NewScanner(os.Stdin);` + body + "}"})
			comparePlain(t, map[string]string{name: src}, []plainInput{{stdin: "X\n\xffY\r\n"}}, "dev")
		})
	}
}
