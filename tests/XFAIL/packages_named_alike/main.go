package main

import (
	"fmt"

	"example.com/packages-named-alike/a+b"
	"example.com/packages-named-alike/a-b"
	"example.com/packages-named-alike/a.b"
	"example.com/packages-named-alike/a/b"
	"example.com/packages-named-alike/a_b"
	"example.com/packages-named-alike/a_package_whose_import_path_is_much_longer_than_the_name_of_a_file_that_the_linker_on_windows_opens/and_one_below_it"
	"example.com/packages-named-alike/a~b"
)

func main() {
	fmt.Printf("%T %v\n", dash.Here(), dash.Here())
	fmt.Printf("%T %v\n", line.Here(), line.Here())
	fmt.Printf("%T %v\n", dot.Here(), dot.Here())
	fmt.Printf("%T %v\n", wave.Here(), wave.Here())
	fmt.Printf("%T %v\n", plus.Here(), plus.Here())
	fmt.Printf("%T %v\n", slash.Here(), slash.Here())
	fmt.Printf("%T %v\n", long.Here(), long.Here())
}
