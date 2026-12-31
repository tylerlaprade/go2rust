package main

import (
	"example.org/p_packages_named_as_rusts/env"
	"example.org/p_packages_named_as_rusts/process"
	"fmt"
	"os"
)

func main() {
	setting := env.Setting{Name: "home"}
	fmt.Println(setting.Name, env.Words(len(os.Args)))
	process.Stop(len(os.Args))
	process.Stop(3)
}
