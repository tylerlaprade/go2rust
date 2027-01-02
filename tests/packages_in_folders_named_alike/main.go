package main

import (
	crand "crypto/rand"
	"fmt"
	"log"
	"math/rand"
	"os"
	"path/filepath"
	"reflect"
	"runtime"
	"strings"

	a "example.com/alike/a/util"
	b "example.com/alike/b/util"
	"example.com/alike/util"
	other "example.com/other/util"
)

func named(f any) string {
	fn := runtime.FuncForPC(reflect.ValueOf(f).Pointer())
	file, line := fn.FileLine(fn.Entry())
	folder := filepath.Dir(file)
	return fmt.Sprint(fn.Name(), " ", filepath.Base(filepath.Dir(folder)), "/", filepath.Base(folder), "/", filepath.Base(file), " ", line)
}

func crash(index func([]int, int) int) {
	defer func() {
		fmt.Println(recover())
		pcs := make([]uintptr, 20)
		frames := runtime.CallersFrames(pcs[:runtime.Callers(0, pcs)])
		for {
			frame, more := frames.Next()
			if strings.HasPrefix(frame.Function, "example.com/") || strings.HasPrefix(frame.Function, "main.") {
				fmt.Println(frame.Function, filepath.Base(frame.File), frame.Line)
			}
			if !more {
				return
			}
		}
	}()
	index([]int{1, 2, 3}, 3)
}

func main() {
	fmt.Println(util.Where())
	fmt.Println(a.Where())
	fmt.Println(b.Where())
	fmt.Println(other.Where())
	l := log.New(os.Stdout, "", log.Lshortfile)
	util.Log(l)
	a.Log(l)
	b.Log(l)
	other.Log(l)
	fmt.Println(util.Closure()())
	fmt.Println(other.Closure()())
	fmt.Println(util.Generic(1))
	fmt.Println(other.Generic("s"))
	fmt.Println(util.Go(), other.Go())
	for _, f := range []any{util.Index, a.Index, b.Index, other.Index, rand.Perm, crand.Int} {
		fmt.Println(named(f))
	}
	crash(util.Index)
	crash(a.Index)
	crash(b.Index)
	crash(other.Index)
}
