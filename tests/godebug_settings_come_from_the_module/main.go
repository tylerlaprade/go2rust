//go:debug urlstrictcolons=1
package main

import (
	"fmt"
	"math/rand"
	"net/url"
	"os"
	"os/exec"
	"runtime"
	"strings"
)

func panicsWithNil() (got any, returned bool) {
	defer func() { got = recover() }()
	panic(nil)
}

func seedRepeats() bool {
	rand.Seed(1)
	first := rand.Int63()
	rand.Seed(1)
	return rand.Int63() == first
}

func show(when string) {
	got, _ := panicsWithNil()
	_, err := url.Parse("http://a:b:80/")
	fmt.Printf("%s: panic(nil) gives %v, a seed repeats %v, colons are refused %v\n", when, got, seedRepeats(), err != nil)
}

func message(report string) string {
	last := ""
	for _, line := range strings.Split(report, "\n") {
		line = strings.TrimSpace(line)
		if strings.HasPrefix(line, "goroutine ") {
			break
		}
		if strings.HasPrefix(line, "panic: ") || strings.HasPrefix(line, "fatal error: ") {
			last, _, _ = strings.Cut(line, " [recovered")
		}
	}
	return last
}

func child(settings, what string) {
	exe, err := os.Executable()
	if err != nil {
		panic(err)
	}
	command := exec.Command(exe, what)
	command.Env = append(os.Environ(), "GODEBUG="+settings)
	var errs strings.Builder
	command.Stderr = &errs
	out, err := command.Output()
	fmt.Printf("GODEBUG=%s, %s, %v\n%s", settings, what, err, out)
	if what != "crash while exiting" {
		fmt.Printf("  %q\n", message(errs.String()))
	}
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "show":
			show("  at start")
			os.Unsetenv("GODEBUG")
			show("  unset")
		case "crash":
			panic(nil)
		case "crash twice":
			defer func() {
				fmt.Println("  recovered", recover())
				panic(nil)
			}()
			panic(nil)
		case "crash after another":
			defer func() { panic(nil) }()
			panic("another")
		case "crash while exiting":
			defer func() { panic(nil) }()
			runtime.Goexit()
		}
		return
	}
	os.Unsetenv("GODEBUG")
	show("the module's")
	for _, settings := range []string{
		"panicnil=0", "randseednop=1", "urlstrictcolons=0", "panicnil=0,panicnil=1", "panicnil=1,panicnil=0",
		"panicnil=0,panicnil=x", "panicnil", "nosuch=1", "", "panicnil=2", "asynctimerchan=1",
	} {
		os.Setenv("GODEBUG", settings)
		show(settings)
	}
	os.Setenv("GODEBUG", "panicnil=0,randseednop=1")
	os.Unsetenv("GODEBUG")
	show("unset")
	for _, settings := range []string{
		"", "panicnil=0", "randseednop=1,urlstrictcolons=0", "panicnil=0,panicnil=x", "nosuch=1", "asynctimerchan=0",
		"asynctimerchan=1", "asynctimerchan=2", "panicnil=0,x509sha1=1,tlskyber=0", "x509keypairleaf=0", "cgocheck=0", "cgocheck=2",
		"cgocheck=2,x509sha1=1", "x509sha1=1,cgocheck=2",
	} {
		child(settings, "show")
	}
	for _, what := range []string{"crash", "crash twice", "crash after another", "crash while exiting"} {
		child("panicnil=0", what)
		child("panicnil=1", what)
	}
	child("", "crash")
	os.Setenv("GODEBUG", "panicnil=0")
	os.Clearenv()
	show("cleared")
}
