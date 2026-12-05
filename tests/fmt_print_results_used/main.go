package main

import (
	"fmt"
	"os"
	"strings"
)

// The results of fmt.Println, fmt.Printf and fmt.Fprintf to os.Stdout are
// the number of bytes written and a nil error, which a program can use:
// if _, err := fmt.Fprintf(os.Stdout, ...); err != nil.

func main() {
	n, err := fmt.Fprintf(os.Stdout, "%s %d\n", "count", 3)
	fmt.Println(n, err)
	n2, err2 := fmt.Println("hello")
	fmt.Println(n2, err2)
	n3, _ := fmt.Printf("x=%d\n", 7)
	_, err4 := fmt.Fprintln(os.Stdout, "to stdout")
	var sb strings.Builder
	n5, err5 := fmt.Fprint(&sb, "abc", 1)
	fmt.Println(n3, err4, n5, err5, sb.String())
	if _, err := fmt.Fprintf(os.Stdout, "check %v\n", true); err != nil {
		fmt.Println("failed")
	}
	total := 0
	for _, w := range []string{"a", "bb"} {
		k, _ := fmt.Print(w, " ")
		total += k
	}
	fmt.Println(total)
}
