package main

import (
	"bytes"
	"fmt"
	"runtime/coverage"
)

func main() {
	var out bytes.Buffer
	fmt.Println(coverage.WriteMeta(&out))
	fmt.Println(coverage.WriteCounters(&out))
	fmt.Println(coverage.WriteMetaDir("nowhere"))
	fmt.Println(coverage.WriteCountersDir("nowhere"))
	fmt.Println(coverage.ClearCounters())
	fmt.Println(out.Len())
}
