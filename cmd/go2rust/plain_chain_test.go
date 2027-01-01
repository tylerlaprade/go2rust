package main

var chainParts = map[string]string{
	"node":  "type node struct {\n\tvalue int\n\tnext  *node\n}",
	"chain": "func chain() *node { return &node{1, &node{2, &node{3, nil}}} }",
	"ahead": "func ahead(n *node) *node { if n.next != nil { return n.next }; return n }",
	"split": "func split(n *node) (*node, int) { return n, n.value }",
}

var chainHolders = []holder{
	{"link receiver", "func (n *node) use() {\n\tBODY\n}\n\nfunc main() {\n\tn := chain()\n\tn.use()\n\tif n.next != nil {\n\t\tn.next.use()\n\t}\n\tfmt.Println(n.value, n.next.value)\n}", "n", "n", "n"},
	{"link parameter", "func use(n *node) {\n\tBODY\n}\n\nfunc main() {\n\tn := chain()\n\tuse(n)\n\tuse(n.next.next)\n\tfmt.Println(n.value, n.next.value)\n}", "n", "n", "n"},
	{"link parameter that may be nil", "func use(n *node) {\n\tif n == nil {\n\t\treturn\n\t}\n\tBODY\n}\n\nfunc main() {\n\tn := chain()\n\tuse(n)\n\tuse(nil)\n\tfmt.Println(n.value, n.next.value)\n}", "n", "n", "n"},
	{"link local", "func main() {\n\tfirst := chain()\n\tn := first\n\tBODY\n\tfmt.Println(first.value, first.next.value)\n}", "n", "n", "n"},
	{"link in a field", "type holds struct{ n *node }\n\nfunc main() {\n\th := holds{chain()}\n\tfirst := h.n\n\tBODY\n\tfmt.Println(first.value, first.next.value)\n}", "h.n", "h.n", "h.n"},
}

var chainUses = []heldUse{
	{"move to the end", `for VALUE.next != nil { VALUE = VALUE.next }; fmt.Println(VALUE.value)`},
	{"count while moving", `steps := 1; for VALUE.next != nil { VALUE = VALUE.next; steps++ }; fmt.Println(steps)`},
	{"add up after moving", `total := VALUE.value; for VALUE.next != nil { VALUE = VALUE.next; total += VALUE.value }; fmt.Println(total)`},
	{"look ahead after moving", `for VALUE.next != nil { VALUE = VALUE.next; fmt.Println(VALUE.next == nil) }`},
	{"read the next one after moving", `for VALUE.next != nil { VALUE = VALUE.next; if VALUE.next != nil { fmt.Println(VALUE.next.value) } }`},
	{"read the next one, then move", `for VALUE.next != nil { fmt.Println(VALUE.next.value); VALUE = VALUE.next; fmt.Println(VALUE.value) }`},
	{"move in the header", `for ; VALUE.next != nil; VALUE = VALUE.next { fmt.Println(VALUE.value, VALUE.next.value) }`},
	{"move in the body and the header", `for ; VALUE.next != nil && VALUE.next.next != nil; VALUE = VALUE.next { VALUE = VALUE.next; fmt.Println(VALUE.value) }`},
	{"move two at once", `for VALUE.next != nil && VALUE.next.next != nil { VALUE = VALUE.next.next; fmt.Println(VALUE.value) }`},
	{"move in a branch", `for VALUE.next != nil { if VALUE.value == 1 { VALUE = VALUE.next; continue }; VALUE = VALUE.next; fmt.Println(VALUE.value) }`},
	{"move once after a test", `if VALUE.next != nil { VALUE = VALUE.next; fmt.Println(VALUE.value) }`},
	{"leave, or move", `if VALUE.next == nil { fmt.Println("last"); return }; VALUE = VALUE.next; fmt.Println(VALUE.value)`},
	{"leave, or move and look ahead", `if VALUE.next == nil { fmt.Println("last"); return }; VALUE = VALUE.next; fmt.Println(VALUE.next == nil)`},
	{"leave, or change the next one and move", `if VALUE.next == nil { fmt.Println("last"); return }; VALUE.next.value++; VALUE = VALUE.next; fmt.Println(VALUE.value)`},
	{"leave, or read the next one", `if VALUE.next == nil { fmt.Println("last"); return }; fmt.Println(VALUE.next.value, VALUE.value)`},
	{"leave a loop, or move", `for { if VALUE.next == nil { break }; VALUE = VALUE.next; fmt.Println(VALUE.value) }`},
	{"move past the end", `for VALUE != nil { fmt.Println(VALUE.value); VALUE = VALUE.next }`},
	{"move past the end and count", `steps := 0; for VALUE != nil { VALUE = VALUE.next; steps++ }; fmt.Println(steps)`},
	{"keep the one before", `before := VALUE; for VALUE.next != nil { before = VALUE; VALUE = VALUE.next }; fmt.Println(before.value, VALUE.value)`},
	{"change each after moving", `for VALUE.next != nil { VALUE = VALUE.next; VALUE.value += 10 }; fmt.Println(VALUE.value)`},
	{"move to what a call gives", `VALUE = ahead(VALUE); fmt.Println(VALUE.value)`},
	{"move to what a call gives beside another variable", `n2 := 0; VALUE, n2 = split(VALUE); fmt.Println(VALUE.value, n2)`},
	{"move to a new one", `VALUE = &node{9, VALUE}; fmt.Println(VALUE.value, VALUE.next.value)`},
	{"move without a test", `VALUE = VALUE.next; fmt.Println("moved")`},
}
