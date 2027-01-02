package early

import "fmt"

var Started = start()

func start() int {
	fmt.Println("early starts")
	return 3
}
