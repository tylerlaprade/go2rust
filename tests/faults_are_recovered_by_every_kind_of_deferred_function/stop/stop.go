package stop

import "fmt"

func Fault(said *string) { *said += fmt.Sprint(" elsewhere: ", recover()) }

type Keeper struct{ Name string }

func (k Keeper) Fault(said *string) { *said += fmt.Sprint(" ", k.Name, ": ", recover()) }

func Any[T any](mark T, said *string) { *said += fmt.Sprint(" ", mark, ": ", recover()) }
