// A struct of a package that is not translated from source starts with its
// fields at their zero values, as Go's does (#420), here with a goroutine
// reading one too.
package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"syscall"
)

func main() {
	id := &ast.Ident{}
	fmt.Println(id.Name == "", len(id.Name))
	id.Name = "x"
	fmt.Println(id.Name)
	var lit ast.BasicLit
	fmt.Println(lit.Value == "", lit.ValuePos == token.NoPos)
	lit.Value = "42"
	fmt.Println(lit.Value, len(lit.Value))
	idents := []*ast.Ident{{}, {Name: "y"}}
	fmt.Println(idents[0].Name == "", idents[1].Name)
	// A pointer field starts nil: PidFD is a *int, whose Rust field is the
	// same cell an int field is.
	attr := &syscall.SysProcAttr{}
	fmt.Println(attr.PidFD == nil, attr.Setpgid)

	done := make(chan bool)
	go func() { done <- (&ast.Ident{}).Name == "" }()
	fmt.Println(<-done)
}
