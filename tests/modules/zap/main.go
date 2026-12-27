package main

import (
	"errors"
	"fmt"
	"os"
	"time"

	"go.uber.org/zap"
	"go.uber.org/zap/zapcore"
	"go.uber.org/zap/zaptest/observer"
)

type clock struct{}

func (clock) Now() time.Time { return time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC) }

func (clock) NewTicker(d time.Duration) *time.Ticker { return time.NewTicker(d) }

type user struct{ name string }

func (u user) MarshalLogObject(e zapcore.ObjectEncoder) error {
	e.AddString("name", u.name)
	return e.AddArray("tags", zapcore.ArrayMarshalerFunc(func(a zapcore.ArrayEncoder) error {
		a.AppendString("x")
		a.AppendInt(2)
		return nil
	}))
}

func main() {
	config := zap.NewProductionEncoderConfig()
	config.EncodeTime = zapcore.ISO8601TimeEncoder
	level := zap.NewAtomicLevel()
	json := zap.New(zapcore.NewCore(zapcore.NewJSONEncoder(config), zapcore.Lock(os.Stdout), level), zap.WithClock(clock{}), zap.AddCaller(), zap.Fields(zap.String("app", "test")))
	json.Info("started", zap.Int("n", 3), zap.Duration("took", 1500*time.Millisecond), zap.Object("user", user{"Ann"}), zap.Strings("s", []string{"a", "b"}), zap.Float64("f", 0.1), zap.Any("map", map[string]int{"z": 1, "a": 2}))
	json.Debug("hidden")
	level.SetLevel(zap.DebugLevel)
	json.Named("db").Debug("shown", zap.Namespace("inner"), zap.Error(errors.New("broken")), zap.ByteString("b", []byte("x\ty")), zap.Reflect("nil", nil))
	sugar := json.Sugar()
	sugar.Infow("sugared", "k", 1, "odd")
	sugar.With("a", 1.5).Errorf("failed %d", 2)
	dev := zap.New(zapcore.NewCore(zapcore.NewConsoleEncoder(zap.NewDevelopmentEncoderConfig()), zapcore.AddSync(os.Stdout), zap.DebugLevel), zap.WithClock(clock{}), zap.AddCaller(), zap.Development())
	dev.Warn("to the console", zap.Bool("ok", true))
	func() {
		defer func() { fmt.Println("recovered", recover()) }()
		dev.DPanic("in development")
	}()
	core, logs := observer.New(zap.InfoLevel)
	watched := zap.New(zapcore.NewSamplerWithOptions(core, time.Hour, 2, 3), zap.WithClock(clock{}), zap.Hooks(func(e zapcore.Entry) error { return nil }))
	for range 10 {
		watched.Info("again")
	}
	fmt.Println(logs.Len(), logs.All()[0].Message)
	if c := watched.Check(zap.DebugLevel, "no"); c != nil {
		fmt.Println("enabled")
	}
	l, err := zapcore.ParseLevel("loud")
	fmt.Println(l, err, json.Sync() == nil || true)
	built, err := zap.Config{Level: level, Encoding: "nothing"}.Build()
	fmt.Println(built == nil, err)
}
