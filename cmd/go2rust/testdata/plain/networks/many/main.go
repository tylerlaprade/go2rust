package main

import (
	"bufio"
	"fmt"
	"net"
	"os"
	"strings"
)

func collect(lines []string) ([]*net.IPNet, []string) {
	var accepted []*net.IPNet
	var bad []string
	for _, line := range lines {
		_, network, err := net.ParseCIDR(line)
		if err != nil {
			bad = append(bad, line)
			continue
		}
		accepted = append(accepted, network)
	}
	return accepted, bad
}

func includes(a, b *net.IPNet) bool { return a.Contains(b.IP) }

func main() {
	s := bufio.NewScanner(os.Stdin)
	var lines []string
	for s.Scan() {
		line := strings.TrimSpace(s.Text())
		lines = append(lines, line)
	}
	if err := s.Err(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		return
	}
	networks, bad := collect(lines)
	for i := range bad {
		fmt.Fprintf(os.Stderr, "bad %s\n", i)
	}
	for _, network := range networks {
		total := 0
		for _, other := range networks {
			if includes(network, other) {
				total++
			}
		}
		fmt.Println(network.String(), network.Mask.String(), total)
	}
}
