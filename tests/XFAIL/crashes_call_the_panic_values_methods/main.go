package main

import (
	"errors"
	"fmt"
	"os"
	"os/exec"
	"strconv"
	"strings"
)

type Failure int

func (f Failure) Error() string {
	fmt.Println("Error of failure", int(f))
	return "failure " + strconv.Itoa(int(f))
}

type Named struct{ name string }

func (n *Named) String() string {
	fmt.Println("String of", n.name)
	return "named " + n.name
}

type Both string

func (b Both) Error() string  { fmt.Println("Error of both"); return "error " + string(b) }
func (b Both) String() string { fmt.Println("String of both"); return "string " + string(b) }

type OnPointer struct{ n int }

func (p *OnPointer) Error() string { fmt.Println("Error of a pointer"); return "not called" }

type WrongError int

func (WrongError) Error() int { fmt.Println("an Error that is no error's"); return 1 }

type Panics int

func (p Panics) Error() string {
	defer fmt.Println("deferred in Error")
	panic("inside Error")
}

type Exits int

func (e Exits) Error() string { os.Exit(int(e)); return "" }

type Celsius float64

func again() {
	defer func() { panic(recover()) }()
	panic(Failure(1))
}

var crashes = []struct {
	name, says string
	run        func()
}{
	{"an error", "failure 1", func() { panic(Failure(1)) }},
	{"an error in a goroutine", "failure 2", func() { go panic(Failure(2)); select {} }},
	{"a value with String", "named one", func() { panic(&Named{"one"}) }},
	{"a value with both", "error text", func() { panic(Both("text")) }},
	{"a method of its pointer", "main.OnPointer", func() { panic(OnPointer{1}) }},
	{"a method with another result", "main.WrongError", func() { panic(WrongError(1)) }},
	{"a wrapped error", "outer: failure 3", func() { panic(fmt.Errorf("outer: %w", Failure(3))) }},
	{"joined errors", "one\ntwo", func() { panic(errors.New("one\ntwo")) }},
	{"a string", "plain", func() { panic("plain") }},
	{"a number", "7", func() { panic(7) }},
	{"a number of a defined type", "main.Celsius", func() { panic(Celsius(1.5)) }},
	{"nil", "panic called with nil argument", func() { panic(nil) }},
	{"an index", "index out of range [5] with length 2", func() { fmt.Println([]int{1, 2}[len(os.Args)+3]) }},
	{"a type assertion", "interface conversion: interface {} is int, not string", func() { fmt.Println(any(1).(string)) }},
	{"a panic during another", "failure 5", func() {
		defer func() { panic(Failure(5)) }()
		panic(Failure(4))
	}},
	{"a panic after a recovered one", "failure 7", func() {
		defer func() { recover(); panic(Failure(7)) }()
		panic(Failure(6))
	}},
	{"a panic with what it recovered", "failure 1", again},
	{"three panics", "failure 10", func() {
		defer func() { panic(Failure(10)) }()
		defer func() { fmt.Println("recovered", recover()) }()
		defer func() { panic(Failure(9)) }()
		panic(Failure(8))
	}},
	{"a panic in a goroutine after a recovered one", "failure 11", func() {
		go func() {
			defer func() { panic(Failure(11)) }()
			defer func() { recover() }()
			panic(Failure(12))
		}()
		select {}
	}},
	{"a panic whose value was panicked with and recovered again", "failure 13", func() {
		defer func() {
			defer func() { recover(); panic(Failure(14)) }()
			panic(Failure(13))
		}()
		panic(Failure(13))
	}},
	{"an Error that panics", "panic while printing panic value", func() { panic(Panics(1)) }},
	{"an Error that ends the program", "", func() { panic(Exits(3)) }},
}

func main() {
	if len(os.Args) > 1 {
		i, err := strconv.Atoi(os.Args[1])
		if err != nil {
			panic(err)
		}
		defer fmt.Println("main's defer")
		crashes[i].run()
	}
	for i, c := range crashes {
		var out, errs strings.Builder
		child := exec.Command(os.Args[0], strconv.Itoa(i))
		child.Stdout, child.Stderr = &out, &errs
		err := child.Run()
		report := strings.ReplaceAll(errs.String(), "\n\t", "\n")
		fmt.Printf("%s: %v, says why: %v\n%s", c.name, err, strings.Contains(report, c.says), out.String())
	}
}
