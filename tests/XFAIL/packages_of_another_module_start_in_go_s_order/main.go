package main

import (
	"fmt"

	"main/ours"

	"example.com/kit/tables"

	"example.com/kit/reads"

	"example.com/kit/raises"

	"example.com/kit/prints"
)

var _ = raises.Name

func main() {
	fmt.Println(ours.Level, reads.Before, prints.Written, tables.Names)
}
