package main

import (
	"bufio"
	"errors"
	"fmt"
	"os"
	"strconv"
)

func half(n int) (int, error) {
	if n%2 != 0 {
		return 0, errors.New("odd {n}")
	}
	return n / 2, nil
}

func size(name string) int {
	switch name {
	case "small":
		return 1
	case "none":
		panic("no size {} for " + name)
	case "number":
		panic(len(name))
	case "pattern":
		panic(fmt.Sprintf("size %5s|%d%%", name, len(name)))
	case "half":
		h, err := half(3)
		if err != nil {
			panic(err)
		}
		return h
	case "parsed":
		n, err := strconv.Atoi("1x")
		if err != nil {
			fmt.Println(err)
			panic(err)
		}
		return n
	case "bool":
		panic(name == "bool")
	}
	panic("unknown")
}

func missing() {
	file, err := os.Open("missing")
	if err != nil {
		panic(err)
	}
	defer file.Close()
	read := bufio.NewScanner(file)
	for read.Scan() {
		if len(read.Text()) == 1 {
			panic(read.Text())
		}
	}
	if err := read.Err(); err != nil {
		panic(err)
	}
	fmt.Println("read")
}

func folder() {
	file, err := os.Open(".")
	if err != nil {
		panic(err)
	}
	defer file.Close()
	read := bufio.NewScanner(file)
	for read.Scan() {
		if len(read.Text()) == 1 {
			panic(read.Text())
		}
	}
	if err := read.Err(); err != nil {
		panic(err)
	}
	fmt.Println("read")
}

func letter() {
	file, err := os.Open("one")
	if err != nil {
		panic(err)
	}
	defer file.Close()
	read := bufio.NewScanner(file)
	for read.Scan() {
		if len(read.Text()) == 1 {
			panic(read.Text())
		}
	}
	if err := read.Err(); err != nil {
		panic(err)
	}
	fmt.Println("read")
}

func main() {
	file, err := os.Open(os.Args[1])
	if err != nil {
		panic(err)
	}
	defer file.Close()
	fmt.Print("before ")
	names := bufio.NewScanner(file)
	for names.Scan() {
		switch len(names.Text()) {
		case 1:
			fmt.Println(size("small"))
		case 2:
			size("none")
		case 3:
			size("number")
		case 4:
			size("pattern")
		case 5:
			size("half")
		case 6:
			size("parsed")
		case 7:
			size("bool")
		case 8:
			size("other")
		case 9:
			missing()
		case 10:
			folder()
		case 11:
			letter()
		}
	}
}
