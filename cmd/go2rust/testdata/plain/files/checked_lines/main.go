package main

import (
	"bufio"
	"errors"
	"fmt"
	"os"
	"strings"
)

func named(line string) (string, error) {
	if len(line) < 2 {
		return "", errors.New("too short")
	}
	line = strings.TrimSpace(line)
	if line == "" {
		return line, errors.New("nothing but spaces")
	}
	if line == "end" {
		return "the end", nil
	}
	return line, nil
}

func either(line string) (string, error) {
	return named(line)
}

func framed(line string) (string, error) {
	name, err := either(line)
	if err != nil {
		return "", err
	}
	return "<" + name + ">", nil
}

func counted(line string) (string, int) {
	return line + ";", len(line)
}

func again(line string) (string, int) {
	return counted(line)
}

func main() {
	if len(os.Args) < 2 {
		fmt.Println("no file")
		return
	}
	file, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println("not opened")
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		if row, err := framed(lines.Text()); err != nil {
			fmt.Println("no row:", err)
		} else {
			fmt.Println(row, len(row))
		}
		text, size := again(lines.Text())
		fmt.Println(text, size)
		name, err := named(lines.Text())
		if err != nil {
			continue
		}
		name += "."
		fmt.Println(name)
	}
}
