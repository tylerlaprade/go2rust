package main

import (
	"fmt"

	"example.org/p_package_list_of_private_records/conf"
)

func main() {
	fmt.Println(len(conf.Spots), len(conf.Named), conf.Count(conf.Made()))
	for _, spot := range conf.Spots {
		fmt.Println(spot.X)
	}
}
