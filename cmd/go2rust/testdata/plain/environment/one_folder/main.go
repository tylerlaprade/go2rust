package main

import (
	"fmt"
	"os"
)

const settings = "settings"

func prepare() {
	if _, err := os.Stat(settings); os.IsNotExist(err) {
		if err := os.Mkdir(settings, 0755); err != nil {
			fmt.Println("no settings:", err)
			os.Exit(1)
		}
		fmt.Println("made the settings")
	}
	_, err := os.Stat("settings\\colors")
	if !os.IsNotExist(err) {
		fmt.Println("there are colors")
	}
	if _, err := os.Stat("input/below"); err != nil {
		if os.IsNotExist(err) {
			fmt.Println("nothing below the input")
		} else {
			fmt.Println("no way to look below the input")
		}
	}
}

func main() {
	prepare()
	prepare()
	path := os.Getenv("TARGET")
	if err := os.Mkdir(path, 0750); err != nil {
		fmt.Println(err)
	}
	if err := os.Mkdir(os.Args[1], os.ModePerm); err != nil {
		fmt.Println("not twice")
	}
	if err := os.Mkdir("closed/inside", 0700); err != nil {
		fmt.Println(err)
	}
	os.Mkdir("input", 0700)
}
