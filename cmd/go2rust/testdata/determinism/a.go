package main

var a1 = a2 + 1
var a2 = len("a")
var _ = func() int { println("blank a"); return 0 }()

func init() { println("init a", a1) }

func main() {}
