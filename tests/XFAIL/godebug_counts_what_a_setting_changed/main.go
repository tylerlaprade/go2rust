package main

import (
	"fmt"
	"math/rand"
	"net/url"
	"os"
	"runtime/metrics"
)

func panicWithNil() {
	defer func() { recover() }()
	panic(nil)
}

func counts(when string) {
	samples := []metrics.Sample{
		{Name: "/godebug/non-default-behavior/panicnil:events"},
		{Name: "/godebug/non-default-behavior/randseednop:events"},
		{Name: "/godebug/non-default-behavior/urlstrictcolons:events"},
		{Name: "/godebug/non-default-behavior/zipinsecurepath:events"},
		{Name: "/godebug/non-default-behavior/http2debug:events"},
		{Name: "/godebug/non-default-behavior/nosuchsetting:events"},
	}
	metrics.Read(samples)
	fmt.Print(when, ":")
	for _, s := range samples {
		if s.Value.Kind() == metrics.KindUint64 {
			fmt.Print(" ", s.Value.Uint64())
		} else {
			fmt.Print(" no count")
		}
	}
	fmt.Println()
}

func main() {
	os.Unsetenv("GODEBUG")
	counts("at start")
	for i := 0; i < 3; i++ {
		panicWithNil()
	}
	counts("three panics")
	rand.Seed(1)
	counts("a seed")
	url.Parse("http://a:b:80/")
	url.Parse("http://a:80/")
	counts("two addresses")
	os.Setenv("GODEBUG", "panicnil=0,randseednop=1,urlstrictcolons=1")
	panicWithNil()
	rand.Seed(1)
	url.Parse("http://a:b:80/")
	counts("today's defaults")
	os.Unsetenv("GODEBUG")
	panicWithNil()
	rand.Seed(1)
	url.Parse("http://a:b:80/")
	counts("the module's again")
}
