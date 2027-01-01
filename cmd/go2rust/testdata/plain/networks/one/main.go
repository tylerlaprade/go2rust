package main

import (
	"bufio"
	"fmt"
	"net"
	"os"
)

func main() {
	lines := bufio.NewScanner(os.Stdin)
	for lines.Scan() {
		_, network, err := net.ParseCIDR(lines.Text())
		if err != nil {
			fmt.Println("invalid")
			continue
		}
		fmt.Println(network.String(), network.Mask.String())
	}
}
