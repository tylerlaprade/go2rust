package main

import (
	"fmt"
	"testing"

	"example.com/app/report"
	"example.com/app/store"
)

type names []string

func (n names) first() string { return n[0] }

func main() {
	fmt.Println(report.Show(store.New(3)), names{"a"}.first(), testing.Testing())
}
