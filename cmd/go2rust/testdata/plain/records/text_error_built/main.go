package main

import "fmt"

type lookupError string

func (e lookupError) Error() string { return "lookup: " + string(e) }

const errNoName = lookupError("no name")

func find(name string) (int, error) {
	if name == "" {
		return 0, errNoName
	}
	if name != "apple" {
		return 0, lookupError(name + " is missing")
	}
	return 3, nil
}

func main() {
	for _, name := range []string{"", "pear", "apple"} {
		n, err := find(name)
		fmt.Println(n, err, err == errNoName, err == lookupError("pear is missing"))
		kept := err
		if kept != nil {
			fmt.Println(kept)
		}
		fmt.Println(kept == err)
	}
	pear := lookupError("pear")
	fmt.Println(string(pear), "["+string(pear)+"]", string(pear) == "pear", "plum" != string(pear))
	for _, name := range []string{"pear", "plum"} {
		fmt.Println(string(pear) == name, name+"" == string(pear), string(pear) == string(errNoName), string(pear) == string(lookupError(name)))
	}
	var blank lookupError
	fmt.Println(string(blank) == "", blank.Error())
}
