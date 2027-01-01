package main

import (
	"bufio"
	"fmt"
	"os"
)

func main() {
	out, err := os.Create("named")
	if err != nil {
		fmt.Println(err)
		return
	}
	defer out.Close()
	writer := bufio.NewWriter(out)
	writer.WriteString("a\nb\n")
	err = writer.Flush()
	if err != nil {
		fmt.Println(err)
		return
	}
	in, err := os.Open("named")
	if err != nil {
		fmt.Println(err)
		return
	}
	defer in.Close()
	lines := bufio.NewScanner(in)
	message := "line:"
	for lines.Scan() {
		fmt.Println(message, lines.Text())
	}
	if err := lines.Err(); err != nil {
		fmt.Println(err)
	}
	fmt.Println(failed(nil))
}
