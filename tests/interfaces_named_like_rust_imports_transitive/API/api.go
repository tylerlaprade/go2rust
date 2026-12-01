package api

type Display interface{ Show() string }

type Item struct{ N int }

func (i Item) Show() string { return "item" }
