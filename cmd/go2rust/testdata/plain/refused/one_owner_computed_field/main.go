package main

import "fmt"

func main() { type T struct{ I int }; s := []T{{1}, {2}}; s[s[0].I].I = 5; fmt.Println(s[1].I) }
