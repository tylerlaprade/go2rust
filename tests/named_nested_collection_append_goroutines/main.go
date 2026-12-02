package main

import "fmt"

// Appending to a defined slice of slices, or to a slice inside a defined
// array or slice of slices, works as it does on the unnamed types.

type rows [][]string

type grid [2][]int

type table [][]int

func more() []string { return []string{"m"} }

func ints() []int { return []int{7} }

type named []int

type line []int

type holder struct{ row []int }

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	r := rows{{"d"}}
	e := []string{"x"}
	r = append(r, []string{"e", "f"}, e, nil, more())
	e[0] = "shared"
	fmt.Println(len(r), r[1][0], r[2][0], len(r[3]), r[4][0])
	r = append(r, rows{{"y"}, {"z"}}...)
	fmt.Println(len(r), r[6][0])
	// A row of r appended again is that row: they share their elements.
	r = append(r, r[1], (r[6]))
	r[1][0] = "g"
	fmt.Println(len(r), r[7][0], r[8][0])

	var g grid
	g[1] = append(g[1], 4, 5)
	g[0] = append(g[0], 1)
	g[1] = append(g[1], g[0]...)
	fmt.Println(g[0], g[1], len(g[1]))
	// A row of a defined array, or of an unnamed slice of slices, too.
	var u [][]int
	u = append(u, []int{6})
	t0 := table{}
	t0 = append(t0, g[1], u[0])
	g[1][0] = 40
	u[0][0] = 60
	fmt.Println(t0, len(t0))
	// Every other kind of row: through a pointer, a field, a call, a
	// conversion, a reslice, a range variable.
	src := []int{1}
	ptr := &src
	h := holder{[]int{2}}
	t1 := table{}
	t1 = append(t1, *ptr, h.row, ints(), []int(named{9}), src[0:1])
	for _, x := range u {
		t1 = append(t1, x)
	}
	src[0] = 10
	h.row[0] = 20
	fmt.Println(t1, len(t1))
	// A row appended by append(u[0], ...), a parenthesized range variable,
	// a nil row, which stays nil, and a nil table with nothing added to it,
	// which stays nil.
	t2 := table{}
	t2 = append(t2, append(u[0], 2))
	for _, x := range u {
		t2 = append(t2, (x))
	}
	t2 = append(t2, nil)
	var t3 table
	t3 = append(t3, table{}...)
	fmt.Println(t2, len(t2), t2[2] == nil, t3 == nil)
	// An append to a row of a defined row type is a new defined row.
	var lines [1]line
	var all []line
	all = append(all, append(lines[0], 3))
	var boxed any = append(lines[0], 4)
	got, isLine := boxed.(line)
	fmt.Println(all, got, isLine)

	t := table{{1}, nil}
	t[1] = append(t[1], 2, 3)
	t[0] = append(t[0], t[1]...)
	fmt.Println(t[0], t[1], len(t))
}
