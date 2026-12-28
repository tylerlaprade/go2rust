package main

import (
	"fmt"
	"package_variables_and_the_locals_that_hide_them/store"
	. "package_variables_and_the_locals_that_hide_them/store"
	"runtime"
	"strings"
	"sync"
)

type tree struct {
	left, right *tree
	keys        [4]int
	next        []tree
}

type length int

func (l length) String() string { return fmt.Sprintf("%dm", int(l)) }
func (l *length) Grow(n int)    { *l += length(n) }

type Global struct{ n int }

var (
	names   = []string{"zero", "one", "two"}
	other   = []string{"nil", "uno", "dos"}
	table   [4]int
	root           = &tree{keys: [4]int{1, 2, 3, 4}}
	value          = tree{next: make([]tree, 2)}
	text           = "text"
	size    length = 3
	mu      sync.Mutex
	ages    = map[string]int{"ann": 30}
	v1, v2  = pair()
	r_      = 5
	place_  = 6
	next_   = 7
	defers  = 8
	match   = 9
	global  = Global{10}
	p, i, x = 1, 2, 3
	err     error
	ok          = true
	f           = func() int { return x }
	_           = note("blank")
	any0    any = size
)

func pair() (int, string) { return 11, "pair" }

func note(s string) int { fmt.Println("note", s); return 0 }

func swapNames() int {
	names, other = other, names
	return 1
}

func hides(names []string, size int) (err string, x int) {
	for i, v1 := range names {
		x += i * size
		err += v1
	}
	if ok := len(err) > 3; ok {
		err += "!"
	}
	switch p := any(size).(type) {
	case int:
		x += p
	case string:
		err += p
	}
	f := func(text string, i int) (table string) {
		defer func() { table += "." }()
		return strings.Repeat(text, i)
	}
	return err + f("ab", 2), x
}

func hidesTwice() int {
	x := x + 1
	{
		x := x * 10
		x++
		if x := x + 1; x > 0 {
			return x
		}
	}
	return x
}

func hidesAroundGoto(n int) (total int) {
	x := n
again:
	total += x
	if x > 0 {
		x := x - 1
		fmt.Println("inner", x)
	}
	{
		p := total
	inner:
		x := p + x
		if x < 20 {
			p += 5
			goto inner
		}
		total = x
	}
	x--
	if x > 0 {
		goto again
	}
	return total + p
}

func (tree *tree) count() int {
	if tree == nil {
		return 0
	}
	return 1 + tree.left.count() + tree.right.count()
}

func generic[T fmt.Stringer](size T, names ...T) string {
	text := size.String()
	for _, x := range names {
		text += x.String()
	}
	return text
}

func caught(what string, f func()) {
	defer func() {
		if err := recover(); err != nil {
			fmt.Println(what, err)
		}
	}()
	f()
}

func main() {
	fmt.Println(names[swapNames()], names, other)
	names[0], names[swapNames()] = "swapped", "in the old one"
	fmt.Println(names, other)
	table[2] += 5
	table[swapNames()]++
	p1 := &table[2]
	*p1 *= 2
	fmt.Println(table, len(table), names[1:])

	root.left = &tree{keys: [4]int{9}}
	root.left.right = root.left
	root.left.right = nil
	root.keys[1] <<= 3
	fmt.Println(root.count(), root.keys, root.left.keys[0], *&root.keys[3])
	value.next[1].keys[2] = 40
	value.next[1].next = append(value.next[1].next, tree{keys: [4]int{1: 6}})
	inner := &value.next[1].next[0]
	inner.keys[1]++
	fmt.Println(value.next[1].keys, value.next[1].next[0].keys)
	caught("nil field", func() { value.left.keys[0] = note("value first") })
	caught("out of range", func() { fmt.Println(table[len(names)+x]) })

	size.Grow(4)
	grow := size.Grow
	grow(1)
	describe := size.String
	size = 100
	fmt.Println(size, describe(), any0, text[1:], text[2], string(text[0]))
	mu.Lock()
	mu.Unlock()
	where := &mu
	fmt.Println(where == &mu, where.TryLock())
	ages["bob"]++
	ages["ann"] += p
	delete(ages, "none")
	if age, ok := ages["ann"]; ok {
		fmt.Println(age, len(ages), ages["nobody"])
	}
	fmt.Println(v1, v2, r_, place_, next_, defers, match, global, p, i, x, err, ok, f())
	defers++
	match -= 2
	global.n++
	*(&place_) = 60
	func() {
		defer func() { place_++; next_ *= 2 }()
		v1, v2 := v2, v1
		r_ = v2 + len(v1)
	}()
	fmt.Println(r_, place_, next_, defers, match, global)
	fmt.Println(hides([]string{"ab", "cd"}, 3))
	fmt.Println(hidesTwice(), x, hidesAroundGoto(3))
	fmt.Println(generic(size, 1, 2))

	store.Default.Size[1] = 20
	Default.Names[0] += "z"
	Default.Next = &store.Default
	Default.Next.Next.Size[2]++
	Counts["second"] = store.Hook(2)
	store.Hook = func(n int) int { return -n }
	Grid[1][swapNames()] = 8
	Match := Match + 1
	store.Mu.Lock()
	Mu.Unlock()
	fmt.Println(store.Default.Names, store.Default.Size, store.Counts, Grid, Hook(5), Match, store.Match, Total())
	runtime.MemProfileRate = 1
	fmt.Println(runtime.MemProfileRate)

	var wg sync.WaitGroup
	for range 8 {
		wg.Go(func() {
			mu := &mu
			_ = mu
			store.Mu.Lock()
			defer store.Mu.Unlock()
			table[0]++
		})
	}
	wg.Wait()
	fmt.Println(table[0])
}
