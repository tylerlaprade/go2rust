package main

import "fmt"

type strings struct{ X string }

func (s strings) TrimSpace() string { return "mine" }

type math int

func (m math) Abs() int { return 7 }

func main() {
	s := strings{" a "}
	fmt.Println(s.TrimSpace(), math(-3).Abs())
}
