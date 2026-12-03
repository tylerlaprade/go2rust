// A program of the everyday kind: a bitmask type with a String method, a
// linked list reversed in place and printed through a nil-safe String, a
// query builder of chained pointer methods, and switches over strings and
// bytes.
package main

import (
	"fmt"
	"strings"
)

type Perm uint8

const (
	Read Perm = 1 << iota
	Write
	Exec
)

func (p Perm) String() string {
	if p == 0 {
		return "---"
	}
	var sb strings.Builder
	for _, x := range []struct {
		bit Perm
		ch  byte
	}{{Read, 'r'}, {Write, 'w'}, {Exec, 'x'}} {
		if p&x.bit != 0 {
			sb.WriteByte(x.ch)
		} else {
			sb.WriteByte('-')
		}
	}
	return sb.String()
}

type Node struct {
	Val  int
	Next *Node
}

func (n *Node) String() string {
	var parts []string
	for c := n; c != nil; c = c.Next {
		parts = append(parts, fmt.Sprint(c.Val))
	}
	return "[" + strings.Join(parts, "->") + "]"
}

func (n *Node) Reverse() *Node {
	var prev *Node
	for cur := n; cur != nil; {
		next := cur.Next
		cur.Next = prev
		prev, cur = cur, next
	}
	return prev
}

type Query struct {
	table string
	where []string
	limit int
	order string
}

func From(t string) *Query                 { return &Query{table: t, limit: -1} }
func (q *Query) Where(c string) *Query      { q.where = append(q.where, c); return q }
func (q *Query) Limit(n int) *Query         { q.limit = n; return q }
func (q *Query) OrderBy(col string) *Query { q.order = col; return q }
func (q Query) SQL() string {
	s := "SELECT * FROM " + q.table
	if len(q.where) > 0 {
		s += " WHERE " + strings.Join(q.where, " AND ")
	}
	if q.order != "" {
		s += " ORDER BY " + q.order
	}
	if q.limit >= 0 {
		s += fmt.Sprintf(" LIMIT %d", q.limit)
	}
	return s
}

func classify(s string) string {
	switch {
	case s == "":
		return "empty"
	case strings.HasPrefix(s, "#"):
		return "comment"
	}
	switch s[0] {
	case '0', '1', '2', '3', '4', '5', '6', '7', '8', '9':
		return "number"
	case '"':
		return "string"
	}
	return "word"
}

func main() {
	p := Read | Exec
	fmt.Println(p, Perm(0), Read|Write|Exec, p&^Exec, p|Write)
	fmt.Printf("%v %d %08b %s\n", p, p, p, Write)
	perms := map[string]Perm{"a": Read, "b": Read | Write}
	perms["a"] |= Exec
	fmt.Println(perms)

	var head *Node
	for i := 5; i >= 1; i-- {
		head = &Node{i, head}
	}
	fmt.Println(head)
	head = head.Reverse()
	fmt.Println(head, head.Next.Val)
	var empty *Node
	fmt.Println(empty.String() == "[]")

	q := From("users").Where("age > 18").Where("active").OrderBy("name").Limit(10)
	fmt.Println(q.SQL())
	fmt.Println(From("logs").SQL())

	for _, s := range []string{"", "# hi", "42", `"x"`, "go"} {
		fmt.Print(classify(s), " ")
	}
	fmt.Println()
	var a, b int
	var op string
	n, err := fmt.Sscanf("12 + 30", "%d %s %d", &a, &op, &b)
	fmt.Println(n, err, a, op, b)
}
