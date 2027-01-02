// runtime/metrics: every metric All describes reads as its kind, and
// the collector's and scheduler's counts read as they are.
package main

import (
	"fmt"
	"runtime"
	"runtime/metrics"
)

func main() {
	descs := metrics.All()
	samples := make([]metrics.Sample, len(descs)+1)
	for i, d := range descs {
		samples[i].Name = d.Name
	}
	samples[len(descs)].Name = "/no/such/metric:bytes"
	runtime.GC()
	metrics.Read(samples)

	kinds := map[metrics.ValueKind]int{}
	good := true
	for i, s := range samples[:len(descs)] {
		k := s.Value.Kind()
		kinds[k]++
		if k != descs[i].Kind {
			good = false
		}
		if k == metrics.KindFloat64Histogram {
			h := s.Value.Float64Histogram()
			good = good && len(h.Buckets) == len(h.Counts)+1
		}
	}
	fmt.Println(len(descs) > 50, good, kinds[metrics.KindBad] == 0, samples[len(descs)].Value.Kind() == metrics.KindBad)

	get := func(name string) metrics.Value {
		s := []metrics.Sample{{Name: name}}
		metrics.Read(s)
		return s[0].Value
	}
	fmt.Println(get("/sched/goroutines:goroutines").Uint64() >= 1)
	fmt.Println(get("/sched/gomaxprocs:threads").Uint64() == uint64(runtime.GOMAXPROCS(0)))
	fmt.Println(get("/gc/cycles/forced:gc-cycles").Uint64() >= 1, get("/gc/cycles/total:gc-cycles").Uint64() >= 1)
	fmt.Println(get("/gc/gogc:percent").Uint64())
	fmt.Println(get("/memory/classes/total:bytes").Uint64() >= get("/memory/classes/heap/objects:bytes").Uint64())
	fmt.Println(get("/cpu/classes/total:cpu-seconds").Float64() >= 0)
}
