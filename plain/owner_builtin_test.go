package plain

import "testing"

func TestShadowedDeleteOnlyReads(t *testing.T) {
	writes(t, `type box struct{m map[int]int};func delete(m map[int]int,k int){fmt.Println("call",m[k])};func(b *box)use(){delete(b.m,1)}
func main(){x:=&box{m:map[int]int{1:2}};x.use();fmt.Println(len(x.m))}`, "(&self)")
}
