package main

import "fmt"

const (
	bright = "\033[1;36m"
	reset  = "\033[0m"
	set    = "{1, 2}"
	line   = "end\n"
	title  = bright + "title" + reset
	loop   = "loop"
	size   = 3
)

func main() {
	const inner = "inner"
	fmt.Println(bright + "Terminal {open}\n" + reset)
	fmt.Println(title, (bright + (set + "%d")), set+"a"+"b", size)
	fmt.Print(bright + "no line" + reset)
	fmt.Print("\n" + line)
	fmt.Print(set + "\n")
	fmt.Printf("%s|%v|%8s\n", bright+"x", loop+"s", set+"y")
	fmt.Println(fmt.Sprintf("%s", inner+loop), "a"+"b")
	{
		const bright = "dim"
		fmt.Println(bright + reset)
	}
}
