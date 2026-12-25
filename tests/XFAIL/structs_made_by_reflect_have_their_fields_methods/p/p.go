package p

type Inner struct{ hidden, Shown int }

func (Inner) secret() int { return 4 }

type Secret interface{ secret() int }

func Local() any { return struct{ a int }{1} }

func Is(x any) bool { _, ok := x.(interface{ secret() int }); return ok }
