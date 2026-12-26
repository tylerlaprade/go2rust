package main

import (
	"errors"
	"fmt"
	"os"
	"time"

	"github.com/sirupsen/logrus"
)

type hook struct{ seen []string }

func (h *hook) Levels() []logrus.Level { return []logrus.Level{logrus.WarnLevel, logrus.ErrorLevel} }

func (h *hook) Fire(e *logrus.Entry) error {
	h.seen = append(h.seen, e.Level.String()+": "+e.Message)
	return nil
}

func main() {
	at := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	h := &hook{}
	log := logrus.New()
	log.SetOutput(os.Stdout)
	log.AddHook(h)
	for _, f := range []logrus.Formatter{&logrus.TextFormatter{DisableColors: true}, &logrus.TextFormatter{ForceColors: true, FullTimestamp: true}, &logrus.JSONFormatter{PrettyPrint: true}, &logrus.JSONFormatter{FieldMap: logrus.FieldMap{logrus.FieldKeyMsg: "message"}}} {
		log.SetFormatter(f)
		log.SetLevel(logrus.InfoLevel)
		e := log.WithTime(at).WithFields(logrus.Fields{"user": "a b", "n": 3, "ok": true, "list": []int{1, 2}})
		e.Info("started")
		e.Debug("hidden")
		e.WithError(errors.New("disk \"full\"")).Errorf("failed %d times", 2)
		log.SetLevel(logrus.TraceLevel)
		e.Trace("shown")
		e.WithField("func", func() {}).Warn("bad field")
	}
	fmt.Println(len(h.seen), h.seen[:2])
	log.SetFormatter(&logrus.TextFormatter{DisableTimestamp: true, DisableColors: true})
	log.SetReportCaller(true)
	func() {
		defer func() {
			e := recover().(*logrus.Entry)
			fmt.Println("recovered", e.Message, e.Caller.Line)
		}()
		log.Panic("stop")
	}()
	level, err := logrus.ParseLevel("loud")
	fmt.Println(level, err)
	log.ExitFunc = func(code int) { fmt.Println("exit", code) }
	log.SetReportCaller(false)
	log.Fatal("over")
}
