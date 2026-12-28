package q

func Far[T any](v T) T { return v }

func Two[A, B any](a A, b B) (B, A) { return b, a }
