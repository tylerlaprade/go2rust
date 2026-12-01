package p

// List is a defined []any another package uses.
type List []any

func Make() List { return List{"made", 2} }
