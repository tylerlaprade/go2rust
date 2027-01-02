package unversioned

func Clauses() (read []func() int) {
	for i := 0; i < 3; i++ {
		read = append(read, func() int { return i })
	}
	return read
}

func Range() (read []func() int) {
	for _, v := range []int{4, 5} {
		read = append(read, func() int { return v })
	}
	return read
}
