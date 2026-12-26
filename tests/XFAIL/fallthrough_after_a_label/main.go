package main

import "fmt"

func verify(mode, root string) []string {
	var done []string
	switch mode {
	case "allow", "prefer":
		done = append(done, "skip")
	case "require":
		if root != "" {
			goto nextCase
		}
		done = append(done, "skip required")
		break
	nextCase:
		fallthrough
	case "verify-ca":
		done = append(done, "authority")
		if root == "both" {
			goto last
		}
		return append(done, "returned")
	last:
		fallthrough
	default:
		done = append(done, "default")
	}
	return done
}

func countdown(n int) (steps []int) {
	switch {
	case n > 0:
	again:
		steps = append(steps, n)
		n--
		if n > 0 {
			goto again
		}
		goto next
	next:
		fallthrough
	case n < -5:
		steps = append(steps, 100)
	}
	return steps
}

func labeledOnly(n int) string {
	switch n {
	case 1:
		if n == 1 {
			goto end
		}
		return "unreached"
	end:
		fallthrough
	case 2:
		return "two"
	}
	return "none"
}

func main() {
	for _, mode := range []string{"allow", "require", "verify-ca", "other"} {
		for _, root := range []string{"", "root", "both"} {
			fmt.Println(mode, root, verify(mode, root))
		}
	}
	fmt.Println(countdown(3), countdown(0), countdown(-6))
	fmt.Println(labeledOnly(1), labeledOnly(2), labeledOnly(3))
}
