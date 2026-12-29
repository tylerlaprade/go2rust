package main

import "fmt"

func main() { m := map[string]string{"x": "y"}; k := "x"; m[k] += k; fmt.Println(k, m[k]) }
