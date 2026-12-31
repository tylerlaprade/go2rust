package main

import (
	"fmt"
	"io"
	"os"
	"test/early"
	"test/quiet"
)

func main() {
	fmt.Println("main", early.Started)
	quiet.Hold()
	fmt.Println("held", true)
	held := quiet.Release()
	fmt.Println("after")
	fmt.Print(held)

	real := os.Stdout
	r, w, err := os.Pipe()
	if err != nil {
		panic(err)
	}
	os.Stdout = w
	fmt.Println("into the pipe", 1.5, []int{1, 2})
	fmt.Printf("%03d\n", 7)
	w.Close()
	fmt.Println("to a closed file")
	os.Stdout = nil
	fmt.Println("to no file")
	os.Stdout = real
	got, _ := io.ReadAll(r)
	fmt.Print("back: ", string(got))

	os.Stdout.Close()
	name := closed()
	defer os.Remove(name)
	if text, err := os.ReadFile(name); err != nil || string(text) != "mine\n" {
		os.Exit(3)
	}
}

func closed() string {
	f, err := os.CreateTemp("", "closed")
	if err != nil {
		panic(err)
	}
	defer f.Close()
	fmt.Println("must not reach the file")
	f.WriteString("mine\n")
	return f.Name()
}
