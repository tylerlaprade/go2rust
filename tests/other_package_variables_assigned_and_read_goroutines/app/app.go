package app

import "example.com/otherpkgvarsgo/conf"

func Setup() {
	conf.Names = append(conf.Names, "app")
	conf.Count++
	conf.Count += 2
	conf.Debug = true
	conf.Limits["app"] = 3
	conf.Current = &conf.Settings{Level: 1}
	conf.Current.Level++
	conf.Default.Name += "+app"
}
