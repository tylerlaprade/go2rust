//go:build go1.22

package older

func Newer() (read []func() int) {
	for i := 0; i < 3; i++ {
		read = append(read, func() int { return i })
	}
	return read
}
