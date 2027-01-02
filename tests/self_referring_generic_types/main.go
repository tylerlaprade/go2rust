package main

import "fmt"

type node[K any] struct {
	key  K
	next *node[K]
	pair *[2]node[K]
	kids []node[K]
}

type link[K comparable] struct {
	key  K
	next *link[K]
}

type tree[K comparable] struct {
	left, right struct{ to *tree[K] }
	both        [2]*tree[K]
	key         K
}

func main() {
	nodes := map[string]*node[string]{}
	nodes["a"] = &node[string]{key: "a"}
	nodes["b"] = &node[string]{key: "b", next: nodes["a"], kids: []node[string]{{key: "c"}}}
	fmt.Println(len(nodes), nodes["b"].next.key, nodes["b"].kids[0].key)
	fmt.Printf("%T %T\n", nodes["a"], nodes["a"].pair)

	a := &link[int]{key: 1}
	seen := map[any]string{link[int]{2, a}: "two"}
	fmt.Println(seen[link[int]{2, a}] == "two", seen[link[int]{2, nil}] == "")

	leaf := &tree[int]{key: 1}
	var x, y any = tree[int]{key: 2, both: [2]*tree[int]{leaf, nil}}, tree[int]{key: 2, both: [2]*tree[int]{leaf, nil}}
	fmt.Println(x == y, x == any(*leaf))

	defer func() { fmt.Println(recover()) }()
	var n any = *nodes["a"]
	fmt.Println(n == n)
}
