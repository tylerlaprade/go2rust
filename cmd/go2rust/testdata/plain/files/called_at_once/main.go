package main

import (
	"bufio"
	"fmt"
	"os"
)

func save(text string) {
	file, err := os.Create("once.txt")
	if err != nil {
		return
	}
	defer file.Close()
	file.WriteString(text)
}

func rounds() int {
	total := 0
	for round := range 4 {
		func() {
			file, err := os.Open("once.txt")
			if err != nil {
				fmt.Println(round, err)
				return
			}
			defer file.Close()
			defer os.Remove("once.txt")
			lines := bufio.NewScanner(file)
			for lines.Scan() {
				if lines.Text() == "stop" {
					fmt.Println("stopped")
					return
				}
				if lines.Text() == "" || lines.Text() == "λ" {
					continue
				}
				if line := lines.Text(); line != "" && line != "c" {
					fmt.Println(round, line)
				}
				total++
			}
		}()
		if round == 1 {
			save("b\nstop\nc\n")
		}
	}
	return total
}

func nested(n int) string {
	text := "start"
	func() {
		defer fmt.Println("outer ends with", n)
		func() {
			defer fmt.Println("inner ends")
			if n > 1 {
				text += " inner"
				return
			}
			text += " small"
		}()
		n++
		if n > 2 {
			return
		}
		text := "hidden"
		fmt.Println(text, n)
	}()
	return text
}

func whole() {
	for i := range 3 {
		func() {
			defer fmt.Println("round", i)
			if i == 1 {
				return
			}
			fmt.Println("in", i)
		}()
	}
}

func main() {
	save("a\n\nλ\n")
	fmt.Println(rounds())
	fmt.Println(nested(1), nested(2))
	whole()
	func() {
		fmt.Println("no return")
	}()
}
