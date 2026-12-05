package main

import (
	"fmt"
	"os"
	"strings"
)

const swapped = "%[2]s before %[1]s\n"

// logf passes its format on, so the format is only known when it runs.
func logf(format string, args ...interface{}) {
	fmt.Printf(format, args...)
}

func describe(format string, args ...any) string {
	return fmt.Sprintf(format, args...)
}

type table struct {
	rows []string
}

func (t *table) addf(format string, args ...any) {
	t.rows = append(t.rows, fmt.Sprintf(format, args...))
}

func main() {
	logf("%[2]d %[1]d\n", 1, 2)
	logf(swapped, "first", "second")
	logf("%[1]s and %[1]q again\n", "echo")
	fmt.Println(describe("%[3]v %[1]v %v", "a", "b", "c"))
	fmt.Println(describe("%[1]*[2]d|", 6, 42))
	fmt.Println(describe("%6.[2]*[1]f|", 3.14159, 2))
	fmt.Println(describe("%[5]d", 1, 2))
	fmt.Println(describe("%[0]d %[x]d %d", 7, 8))
	fmt.Println(describe("%[2]d %d", 1, 2, 3))

	var t table
	for i, name := range []string{"ada", "bob"} {
		t.addf("%-[2]*[1]s|%[3]d", name, 6, i)
	}
	fmt.Println(strings.Join(t.rows, "\n"))

	fmt.Fprintf(os.Stdout, describe("%%[%d]s\n", 1), "made at run time")
}
