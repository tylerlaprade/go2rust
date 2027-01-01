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
