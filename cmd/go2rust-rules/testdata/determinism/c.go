package main

var c1 = c2 + 1
var c2 = len("c")
var _ = func() int { println("blank c"); return 0 }()

func init() { println("init c", c1) }
