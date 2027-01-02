package main

import (
	"strings"
	"testing"
)

func TestPlainSecureDraw(t *testing.T) {
	programs := map[string]string{}
	for name, bound := range map[string]string{"single": "1", "three": "3", "power": "1<<62", "largest": "1<<63-1", "zero": "0", "negative": "-1"} {
		src := `package main
import ("crypto/rand";"math/big";"fmt")
func draw(max int64) int64 {
	v,err:=rand.Int(rand.Reader,big.NewInt(max))
	if err!=nil{panic(err)}
	return v.Int64()
}
func main(){
	var bound int64=LIMIT
	for range 32{
		x:=draw(bound)
		if x<0||x>=bound{fmt.Println("outside")}
	}
	fmt.Println("ok")
}`
		programs[name] = writeModule(t, map[string]string{"go.mod": "module example.org/" + name + "\n\ngo 1.27\n", "main.go": strings.Replace(src, "LIMIT", bound, 1)})
	}
	plainProgramsMatchGo(t, programs, "dev", "release")
}

func TestPlainWideIndexes(t *testing.T) {
	programs := map[string]string{}
	for name, access := range map[string]string{
		"inside":   `a[index(1)]=rhs();println(a[1],a[index(0)])`,
		"negative": `println(a[index(-1)])`,
		"min":      `println(a[index(-1<<63)])`,
		"large":    `a[index(1<<32)]=rhs()`,
		"past":     `a[index(2)]=rhs()`,
		"max":      `var i uint64=1<<64-1;println(a[i])`,
		"mapkey":   `m:=map[int64]int{1<<40:7,-1:8};println(m[index(1<<40)],m[index(-1)],len(a))`,
	} {
		for shape, typ := range map[string]string{"array": "[2]int", "list": "[]int"} {
			id := shape + "_" + name
			src := `package main
func index(n int64)int64{println("index");return n}
func rhs()int{println("rhs");return 9}
func main(){a:=` + typ + `{3,4};` + access + `}`
			programs[id] = writeModule(t, map[string]string{"go.mod": "module example.org/" + id + "\n\ngo 1.27\n", "main.go": src})
		}
	}
	plainProgramsMatchGo(t, programs, "dev", "release")
}
