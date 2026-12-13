// reflect's channels: MakeChan of ChanOf, TrySend and TryRecv, and
// Select over cases built at run time, which a program uses to wait on
// a number of channels it knows only then.
package main

import (
	"fmt"
	"reflect"
	"sort"
)

func main() {
	ct := reflect.ChanOf(reflect.BothDir, reflect.TypeOf(""))
	fmt.Println(ct, ct == reflect.TypeOf(make(chan string)))
	ch := reflect.MakeChan(ct, 2)
	fmt.Println(ch.TrySend(reflect.ValueOf("a")), ch.TrySend(reflect.ValueOf("b")), ch.TrySend(reflect.ValueOf("c")))
	fmt.Println(ch.Len(), ch.Cap())
	v, ok := ch.TryRecv()
	fmt.Println(v, ok)

	var chans []chan int
	for i := 0; i < 4; i++ {
		chans = append(chans, make(chan int, 1))
	}
	for i := range chans {
		if i%2 == 1 {
			chans[i] <- i * 10
		}
	}
	var got []string
	for len(got) < 2 {
		var cases []reflect.SelectCase
		for _, c := range chans {
			cases = append(cases, reflect.SelectCase{Dir: reflect.SelectRecv, Chan: reflect.ValueOf(c)})
		}
		cases = append(cases, reflect.SelectCase{Dir: reflect.SelectDefault})
		i, x, ok := reflect.Select(cases)
		if i == len(chans) {
			break
		}
		got = append(got, fmt.Sprint(i, " ", x, " ", ok))
	}
	sort.Strings(got)
	fmt.Println(got)

	out := make(chan int)
	done := make(chan bool)
	go func() {
		fmt.Println("received", <-out)
		done <- true
	}()
	i, _, _ := reflect.Select([]reflect.SelectCase{
		{Dir: reflect.SelectSend, Chan: reflect.ValueOf(out), Send: reflect.ValueOf(7)},
	})
	<-done
	fmt.Println("sent on case", i)

	ch.Close()
	v, ok = ch.Recv()
	fmt.Println(v, ok)
	v, ok = ch.Recv()
	fmt.Printf("%q %v\n", v, ok)
}
