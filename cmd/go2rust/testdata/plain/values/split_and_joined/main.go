package main

import (
	"fmt"
	"strings"
)

func fields(line string) []string {
	return strings.Split(line, ",")
}

func letters(word string) []string {
	return strings.Split(word, "")
}

func middle(list []string) string {
	return strings.Join(list[1:], "+")
}

func longest(line string) string {
	best := ""
	for _, piece := range strings.Split(line, ",") {
		if len(piece) > len(best) || piece == "ä" {
			best = piece
		}
	}
	return best
}

func first(line string) string {
	for _, piece := range strings.Split(line, ",") {
		return piece
	}
	return "none"
}

func main() {
	for _, line := range []string{"", ",", "a", "a,b", ",a,,b,", "äö,ü", "aaaa", "one, two,three", "日本,語", "a\x00b,c", "e\u0301,f"} {
		parts := fields(line)
		fmt.Println(len(parts), len(strings.Split(line, ",")), len(strings.Split(line, "")), strings.Join(parts, "|"))
		fmt.Println(middle(parts), longest(line), first(line), strings.Join(letters(line), "."))
		for i, piece := range strings.Split(line, "aa") {
			fmt.Printf("%d %s;", i, piece)
		}
		for i, letter := range strings.Split(line, "") {
			letter += "'"
			fmt.Print(i, " ", letter)
		}
		for range strings.Split(line, ", ") {
			fmt.Print("x")
		}
		for i := range strings.Split(line, "b") {
			fmt.Print(i)
		}
		fmt.Println()
	}
	line := "k=v;k2=v2;bare"
	seen := map[string]int{}
	var kept []string
	for _, pair := range strings.Split(line, ";") {
		sides := strings.Split(pair, "=")
		side := sides[0]
		seen[side]++
		seen[pair] += 2
		kept = append(kept, pair, pair+"!")
		pair += "?"
		line = pair + line
		sides[0] = strings.ToUpper("x") + sides[0]
		kept = append(kept, strings.Join(strings.Split(pair, ""), "-"))
		switch sides[len(sides)-1] {
		case "v":
			fmt.Println("v", sides[0])
		case pair:
			fmt.Println("pair")
		default:
			fmt.Println(strings.Join(sides, "/"))
		}
	}
	fmt.Println(line, len(seen), seen["k"], seen["bare"], seen["k=v"], strings.Join(kept, " "))
	for _, text := range kept {
		for _, piece := range strings.Split(text, "=") {
			if strings.HasPrefix(piece, "k") && piece < "k2" {
				fmt.Println("prefix", piece, strings.TrimSpace(piece)+"/"+first(piece))
			}
		}
	}
	all := fields("x,y")
	all = fields("z,w,v")
	all[1] = line
	fmt.Println(strings.Join(all, ","), strings.Join([]string{line, "end"}, all[0]), strings.Join([]string{}, ","))
	fmt.Println(strings.Join(strings.Split("a b c", " "), ""), strings.Split("p/q/r", "/")[1])
}
