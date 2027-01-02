package main

import (
	"example/a"
	_ "example/b"
	"fmt"
	"log"
	"math/rand/v2"
	"os"
	"runtime"
	"runtime/debug"
	"strconv"
	"sync"
	"text/template"
	"time"
	"unique"
	"weak"
)

type lookup struct{ time.Time }

func (lookup) Zed(n int) string { return strconv.Itoa(n) }

func main() {
	t := template.Must(template.New("x").Parse("{{.Year}} {{.Zed 4}} {{(.AddDate 1 0 0).Format \"2006\"}} {{printf \"%T\" .Time.UTC}}\n"))
	fmt.Println(t.Execute(os.Stdout, lookup{time.Unix(0, 0).UTC()}))
	fmt.Println(a.T{}.Reader == nil, a.R.Replace("aa"))
	var m sync.Map
	m.Store(1, 2)
	fmt.Println(m.Load(1))
	h := unique.Make("x")
	p := new([100]int)
	w := weak.Make(p)
	fmt.Println(h.Value(), w.Value() == p)
	runtime.KeepAlive(p)
	r := rand.New(rand.NewPCG(1, 2))
	fmt.Println(r.IntN(1000), r.Perm(5))
	debug.SetGCPercent(50)
	log.SetFlags(0)
	log.SetOutput(os.Stdout)
	defer fmt.Println("deferred")
	defer func() { fmt.Println(recover()) }()
	log.Panicf("x %v", time.Duration(1500)*time.Millisecond)
}
