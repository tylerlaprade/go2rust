package main

type small int8

type pair struct{ first, second small }

func (p pair) most() small {
	p.first = 127
	return p.first + 1
}

var atStart = func() int8 {
	top := int8(127)
	return top + 1
}()

func added[T any](extra T) (T, int8) {
	top := int8(127)
	top++
	return extra, top
}

func least() (n uint8) {
	n--
	return n
}

func looped(times int) int32 {
	total := int32(0)
	for range times {
		top := int32(2147483647)
		total += top * 2
	}
	return total
}

func chosen(from any) int16 {
	switch from.(type) {
	case string:
		least := int16(-32768)
		return -least
	}
	return 0
}

func jumped() int8 {
	top := int8(127)
	if top > 0 {
		goto end
	}
	top = 1
end:
	least := int8(-128)
	return top + least - 1
}

func inside() int8 {
	top := int8(100)
	double := func() int8 {
		mine := int8(100)
		return mine * 2
	}
	return double() + top*2
}

func divided(by int) (message string) {
	defer func() { message = recover().(error).Error() }()
	zero := 0
	return string(rune(by / zero))
}

func indexed() (message string) {
	defer func() { message = recover().(error).Error() }()
	list, at := [3]int{1, 2, 3}, 5
	return string(rune(list[at]))
}

func printWrapped() {
	extra, top := added("extra")
	println(pair{}.most(), atStart, extra, top, least(), looped(3), chosen(""), jumped(), inside())
	println(divided(4))
	println(indexed())
}
