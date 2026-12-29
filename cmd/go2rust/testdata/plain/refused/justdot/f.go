package main

import . "fmt"

func f() string { return Sprintf("%q", "\x00") }
