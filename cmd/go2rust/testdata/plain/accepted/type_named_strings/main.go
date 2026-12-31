package main

import "fmt"

type strings struct{ X string }

func (s strings) TrimSpace() string { return "mine" + s.X }

func main() {
	s := strings{" a "}
	fmt.Println(s.TrimSpace(), s.X)
}
