package other

import "fmt"

func Guard(name string, f func()) {
	defer func() {
		fmt.Println(name, "other:", recover())
	}()
	f()
}

func Below() any {
	return recover()
}
