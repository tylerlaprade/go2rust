package jar

import "sync"

type Jar struct {
	sync.Mutex
	Coins int
}

func (j *Jar) Add(n int) int {
	j.Lock()
	defer j.Unlock()
	j.Coins += n
	return j.Coins
}
