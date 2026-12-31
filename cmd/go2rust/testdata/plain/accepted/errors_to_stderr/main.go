package main

import (
	"errors"
	"fmt"
	"os"
	"strconv"
)

func check(text string) error {
	if _, err := strconv.Atoi(text); err != nil {
		return err
	}
	if text == "0" {
		return errors.New("zero is not a size")
	}
	return nil
}

func main() {
	fmt.Print("sizes: ")
	for i, text := range []string{"4", "0", "x7", "99999999999999999999"} {
		if err := check(text); err != nil {
			fmt.Fprintln(os.Stderr, "size", i+1, "is wrong:", err)
			continue
		}
		fmt.Println(text)
	}
	fmt.Fprint(os.Stderr, "two ", "parts, ")
	fmt.Fprintf(os.Stderr, "%d%% of {%5d|%-6s|%t}", 50, 7, "今夜", true)
	fmt.Fprintf(os.Stderr, "\n%s\n", "done")
	fmt.Fprintln(os.Stderr)
	fmt.Fprint(os.Stderr)
	fmt.Fprintf(os.Stderr, "")
	os.Exit(3)
}
