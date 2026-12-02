package main

import "fmt"

type Node struct {
	val  int
	next *Node
}

type Pair struct{ x struct{ y int } }

type Ints []int

var global = &Node{val: 70}

func build(n int) *Node {
	var head *Node
	for i := n; i > 0; i-- {
		head = &Node{val: i, next: head}
	}
	return head
}

func show(h *Node) {
	for ; h != nil; h = h.next {
		fmt.Print(h.val, " ")
	}
	fmt.Println()
}

// The targets h and h.next are evaluated before either is stored, so
// h.next is the field of the node h held before the statement.
func reverse(h *Node) *Node {
	var prev *Node
	for h != nil {
		h, h.next, prev = h.next, prev, h
	}
	return prev
}

func reverseCursor(h *Node) *Node {
	var prev *Node
	cur := h
	for cur != nil {
		cur.next, prev, cur = prev, cur, cur.next
	}
	return prev
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	l := build(5)
	show(l)
	l = reverse(l)
	show(l)
	l = reverseCursor(l)
	show(l)

	// A pointer target assigned earlier in the statement.
	var first Node
	p := &first
	p, p.val = new(Node), 4
	fmt.Println(first.val, p.val)

	var pair Pair
	q := &pair
	q, q.x.y = new(Pair), 7
	fmt.Println(pair.x.y, q.x.y)

	n, m := 1, 2
	pn := &n
	pn, *pn = &m, 8
	fmt.Println(n, m, *pn)

	a, b := &Node{val: 10}, &Node{val: 20}
	a, b, a.val, b.val = b, a, 11, 21
	fmt.Println(a.val, b.val)

	// An indexed target stores in the slice held before the statement.
	arr := []int{1, 2}
	arr, arr[len(arr)-1] = arr[:len(arr)-1], 3
	fmt.Println(arr, arr[:2])

	old := []int{1, 2, 3}
	s := old
	s, s[0] = []int{7, 8}, 9
	fmt.Println(old, s)

	ns := Ints{4, 5}
	oldNamed := ns
	ns, ns[1] = Ints{6}, 0
	fmt.Println(oldNamed, ns)

	// nil stored by a parallel assignment leaves other pointers to the
	// same value alone.
	var x int
	r := &Node{val: 1}
	keep := r
	r, x = nil, 1
	fmt.Println(keep.val, r == nil, x)

	head := &Node{val: 1, next: &Node{val: 2}}
	second := head.next
	head.next, x = nil, 2
	fmt.Println(second.val, head.next == nil, x)

	c := &Node{val: 3}
	keepC := c
	clearC := func() { c, x = nil, 3 }
	clearC()
	fmt.Println(keepC.val, c == nil, x)

	keepG := global
	global, x = nil, 4
	fmt.Println(keepG.val, global == nil, x)

	nodes := []*Node{{val: 5}, {val: 6}}
	firstNode := nodes[0]
	nodes[0], x = nil, 5
	fmt.Println(firstNode.val, nodes[0] == nil, x)

	byName := map[string]*Node{"a": {val: 8}}
	named := byName["a"]
	byName["a"], x = nil, 6
	fmt.Println(named.val, byName["a"] == nil, x)

	var v Node
	v.next = &Node{val: 9}
	third := v.next
	v.next, x = nil, 7
	fmt.Println(third.val, v.next == nil, x)

	k := 12
	pk := &k
	other := pk
	pk, x = nil, 8
	fmt.Println(*other, pk == nil, x)
}
