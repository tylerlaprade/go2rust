package main

import (
	"fmt"
	"io"
	"math"
	"os"
	"strconv"
	"strings"
)

func main() {
	if os.Args[1] == "slots" {
		slots()
		return
	}
	for _, call := range os.Args[1:] {
		times := 1
		if before, after, found := strings.Cut(call, "*"); found {
			times, _ = strconv.Atoi(before)
			call = after
		}
		name, types, _ := strings.Cut(call, ":")
		for range times {
			scan(name, types)
		}
	}
}

func scan(name, types string) {
	var values []any
	for _, t := range strings.FieldsFunc(types, func(r rune) bool { return r == ',' }) {
		values = append(values, variable(t))
	}
	read := fmt.Scan
	if name == "scanln" {
		read = fmt.Scanln
	}
	count, err := read(values...)
	fmt.Printf("%d %v %t", count, err, err == io.EOF)
	for _, value := range values {
		fmt.Print(" ", show(value))
	}
	fmt.Println()
}

func variable(name string) any {
	switch name {
	case "int8":
		return new(int8(7))
	case "int16":
		return new(int16(7))
	case "int32":
		return new(int32(7))
	case "int64":
		return new(int64(7))
	case "int":
		return new(int(7))
	case "uint8":
		return new(uint8(7))
	case "uint16":
		return new(uint16(7))
	case "uint32":
		return new(uint32(7))
	case "uint64":
		return new(uint64(7))
	case "uint":
		return new(uint(7))
	case "float32":
		return new(float32(7))
	case "float64":
		return new(float64(7))
	case "bool":
		return new(true)
	case "string":
		return new("7")
	case "bytes":
		return new([]byte("7"))
	}
	panic("unknown type " + name)
}

func show(value any) string {
	switch v := value.(type) {
	case *int8:
		return fmt.Sprint(*v)
	case *int16:
		return fmt.Sprint(*v)
	case *int32:
		return fmt.Sprint(*v)
	case *int64:
		return fmt.Sprint(*v)
	case *int:
		return fmt.Sprint(*v)
	case *uint8:
		return fmt.Sprint(*v)
	case *uint16:
		return fmt.Sprint(*v)
	case *uint32:
		return fmt.Sprint(*v)
	case *uint64:
		return fmt.Sprint(*v)
	case *uint:
		return fmt.Sprint(*v)
	case *float32:
		if *v != *v {
			return "NaN"
		}
		return fmt.Sprintf("%08x", math.Float32bits(*v))
	case *float64:
		if *v != *v {
			return "NaN"
		}
		return fmt.Sprintf("%016x", math.Float64bits(*v))
	case *bool:
		return fmt.Sprint(*v)
	case *string:
		return "[" + *v + "]"
	case *[]byte:
		return "[" + string(*v) + "]"
	}
	panic("unknown type")
}

func slots() {
	var name string
	fmt.Print("Enter your name: ")
	if _, err := fmt.Scanln(&name); err != nil {
		fmt.Println("Error reading input:", err)
	} else {
		fmt.Printf("Hello %s, lets play!\n", name)
	}
	balance := uint(200)
	for range 20 {
		fmt.Printf("Enter your bet (balance = $%d, enter 0 to quit): ", balance)
		var bet uint
		if _, err := fmt.Scan(&bet); err != nil {
			fmt.Println("Invalid bet. Please enter a whole non-negative number.")
			continue
		}
		if bet > balance {
			fmt.Println("Insufficient balance. Try again.")
			continue
		}
		fmt.Printf("BET=%d\n", bet)
		if bet == 0 {
			return
		}
	}
}
