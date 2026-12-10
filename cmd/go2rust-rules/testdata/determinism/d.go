package main

var d1 = d2 + 1
var d2 = len("d")
var _ = func() int { println("blank d"); return 0 }()

func init() { println("init d", d1) }
