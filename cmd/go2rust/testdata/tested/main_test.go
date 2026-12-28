package main

import (
	"fmt"
	"os"
	"reflect"
	"runtime"
	"testing"
)

func here() string {
	pc, _, line, _ := runtime.Caller(1)
	return fmt.Sprint(runtime.FuncForPC(pc).Name(), " ", line)
}

func TestNames(t *testing.T) {
	t.Logf("%T %v", names{}, reflect.TypeFor[names]().PkgPath())
	t.Log(here(), testing.Testing())
	t.Log(func() string { return here() }())
	for _, f := range []any{TestNames, func() {}, t.Name, (*testing.T).Name} {
		t.Log(runtime.FuncForPC(reflect.ValueOf(f).Pointer()).Name())
	}
	main()
}

func TestData(t *testing.T) {
	text, err := os.ReadFile("testdata/word.txt")
	t.Logf("%q %v", text, err)
}
