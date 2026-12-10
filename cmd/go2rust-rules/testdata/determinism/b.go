package main

var b1 = b2 + 1
var b2 = len("b")
var _ = func() int { println("blank b"); return 0 }()

func init() { println("init b", b1) }
