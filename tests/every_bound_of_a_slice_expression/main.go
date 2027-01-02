package main

import "fmt"

func try(name string, f func() int) {
	defer func() {
		if e := recover(); e != nil {
			fmt.Println(name, e)
		}
	}()
	fmt.Println(name, f())
}

type bound interface {
	~int | ~int8 | ~uint8 | ~uint | ~uint64 | ~int64
}

func all[T bound](kind string, values []T) {
	s, a, str := make([]int, 3, 5), [4]int{}, "abcd"
	var none []int
	for _, x := range values {
		try(fmt.Sprint(kind, " s[x:] ", x), func() int { return len(s[x:]) })
		try(fmt.Sprint(kind, " s[:x] ", x), func() int { return cap(s[:x]) })
		try(fmt.Sprint(kind, " none[x:] ", x), func() int { return len(none[x:]) })
		try(fmt.Sprint(kind, " none[:x] ", x), func() int { return len(none[:x]) })
		try(fmt.Sprint(kind, " a[x:] ", x), func() int { return len(a[x:]) })
		try(fmt.Sprint(kind, " a[:x] ", x), func() int { return len(a[:x]) })
		try(fmt.Sprint(kind, " str[x:] ", x), func() int { return len(str[x:]) })
		try(fmt.Sprint(kind, " str[:x] ", x), func() int { return len(str[:x]) })
		for _, y := range values {
			try(fmt.Sprint(kind, " s[x:y] ", x, y), func() int { return len(s[x:y]) })
			try(fmt.Sprint(kind, " a[x:y] ", x, y), func() int { return len(a[x:y]) })
			try(fmt.Sprint(kind, " str[x:y] ", x, y), func() int { return len(str[x:y]) })
			try(fmt.Sprint(kind, " s[:x:y] ", x, y), func() int { return cap(s[:x:y]) })
			for _, z := range values {
				try(fmt.Sprint(kind, " s[x:y:z] ", x, y, z), func() int { t := s[x:y:z]; return len(t)*100 + cap(t) })
				try(fmt.Sprint(kind, " a[x:y:z] ", x, y, z), func() int { t := a[x:y:z]; return len(t)*100 + cap(t) })
			}
		}
	}
}

func main() {
	all("int", []int{-1, 0, 2, 4, 6, 1<<63 - 1})
	all("int8", []int8{-128, 2, 6})
	all("uint8", []uint8{0, 4, 255})
	all("uint64", []uint64{3, 1 << 63, 1<<64 - 1})
}
