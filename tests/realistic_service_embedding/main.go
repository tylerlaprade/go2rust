// A service built from embedded parts: a shared *Logger whose mutex and
// lines its users reach as their own, a Counter by value, and an Admin that
// embeds the Service and overrides its Label. The copies keep their own
// counters and share the logger and the perms slice's elements.
package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"
)

type Logger struct {
	mu    sync.Mutex
	lines []string
	level int
}

func (l *Logger) Logf(format string, args ...any) {
	l.mu.Lock()
	defer l.mu.Unlock()
	l.lines = append(l.lines, fmt.Sprintf(format, args...))
}

type Counter struct {
	counts map[string]int
	total  int
}

func (c *Counter) Inc(k string) {
	if c.counts == nil {
		c.counts = map[string]int{}
	}
	c.counts[k]++
	c.total++
}

type Service struct {
	*Logger
	Counter
	Name    string
	enabled bool
}

type Admin struct {
	Service
	perms []string
}

func (a *Admin) Grant(p string) {
	a.perms = append(a.perms, p)
	a.Inc("grant")
	a.Logf("%s granted %s (%d perms, level %d)", a.Name, p, len(a.perms), a.level)
}

type Named interface{ Label() string }

func (s Service) Label() string { return "svc:" + s.Name }
func (a Admin) Label() string   { return "admin:" + a.Name + "/" + a.Service.Label() }

func main() {
	log := &Logger{level: 2}
	svc := Service{Logger: log, Name: "api", enabled: true}
	svc.Inc("start")
	svc.Inc("start")
	svc.Logf("started %s with %d", svc.Name, svc.total)

	adm := &Admin{Service: Service{Logger: log, Name: "root"}}
	adm.Grant("read")
	adm.Grant("write")
	adm.level++
	adm.Logf("level now %d, svc level %d", adm.level, svc.level)
	adm.Counter.total += 10

	fmt.Println(strings.Join(log.lines, "\n"))
	fmt.Println(svc.total, adm.total, adm.counts["grant"], len(adm.Service.Counter.counts))
	for _, n := range []Named{svc, *adm, adm.Service} {
		fmt.Println(n.Label())
	}
	keys := make([]string, 0)
	for k, v := range adm.counts {
		keys = append(keys, fmt.Sprint(k, "=", v))
	}
	sort.Strings(keys)
	fmt.Println(keys, adm.enabled || svc.enabled, adm.Logger == svc.Logger)
	copyAdm := *adm
	copyAdm.Name = "copy"
	copyAdm.total = 0
	copyAdm.perms[0] = "READ"
	fmt.Println(adm.Name, adm.total, adm.perms, copyAdm.Label())
}
