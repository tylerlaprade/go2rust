package main

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
)

func name() string {
	program, err := os.Executable()
	if err != nil {
		panic(err)
	}
	fmt.Println("naming")
	return filepath.Join(filepath.Dir(program), "beside.txt")
}

func save() {
	file, err := os.Create("deferred.txt")
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	defer os.Remove("deferred.txt")
	file.WriteString("a\nb\n")
}

func show(when string) {
	file, err := os.Open("deferred.txt")
	if err != nil {
		fmt.Println(when, err)
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		fmt.Println(when, lines.Text())
	}
}

func beside() int {
	defer fmt.Println("removed")
	defer os.Remove(name())
	file, err := os.Create(name())
	if err != nil {
		return 1
	}
	defer file.Close()
	file.WriteString("saved")
	fmt.Println("saved")
	return 2
}

func counted(word string) string {
	n := 1
	text := "first"
	defer fmt.Println("then", word, n, text, text)
	n++
	text += " and second"
	defer fmt.Printf("%s %d\n", text, n)
	n++
	text = "last"
	fmt.Println(text, n)
	return text
}

func early(stop bool) {
	defer fmt.Println("early", stop)
	if stop {
		return
	}
	defer fmt.Print("late ")
	fmt.Println("not stopped")
}

func guarded() {
	_guard := "the program's own"
	defer fmt.Println("guarded")
	fmt.Println(_guard)
}

func main() {
	defer fmt.Println("never printed after os.Exit")
	save()
	show("after")
	fmt.Println(beside())
	fmt.Println(counted("word"))
	early(true)
	early(false)
	guarded()
	if len(os.Args) == 1 {
		os.Exit(3)
	}
	empty := []int{}
	defer fmt.Println("runs during a panic")
	fmt.Println(empty[len(os.Args)])
}
