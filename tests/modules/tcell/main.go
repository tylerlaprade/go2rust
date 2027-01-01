package main

import (
	"fmt"

	"github.com/gdamore/tcell/v2"
)

func main() {
	s := tcell.NewSimulationScreen("UTF-8")
	if err := s.Init(); err != nil {
		panic(err)
	}
	s.SetSize(12, 3)
	bold := tcell.StyleDefault.Foreground(tcell.ColorRed).Background(tcell.NewRGBColor(1, 2, 3)).Bold(true)
	for i, r := range "hi é" {
		s.SetContent(i, 0, r, nil, bold)
	}
	s.SetContent(0, 1, '世', nil, tcell.StyleDefault)
	s.SetContent(3, 1, 'e', []rune{0x301}, tcell.StyleDefault.Underline(true).Reverse(true))
	s.ShowCursor(4, 2)
	s.Show()
	cells, w, h := s.GetContents()
	x, y, visible := s.GetCursor()
	fmt.Println(w, h, x, y, visible)
	for row := range h {
		for col := range w {
			c := cells[row*w+col]
			fmt.Printf("%q", string(c.Bytes))
		}
		fmt.Println()
	}
	fg, bg, attr := cells[0].Style.Decompose()
	r, g, b := bg.RGB()
	fmt.Println(fg, fg.Name(), r, g, b, attr == tcell.AttrBold, tcell.GetColor("#ff8000").Hex(), tcell.GetColor("navy").TrueColor().Hex())
	go func() {
		s.InjectKey(tcell.KeyRune, 'q', tcell.ModAlt)
		s.InjectKey(tcell.KeyCtrlC, 0, tcell.ModCtrl)
		s.InjectKey(tcell.KeyF5, 0, tcell.ModShift)
		s.InjectMouse(3, 1, tcell.Button1|tcell.WheelUp, tcell.ModCtrl)
		typed := s.InjectKeyBytes([]byte("aé"))
		s.PostEventWait(tcell.NewEventInterrupt(fmt.Sprint("stop ", typed)))
	}()
	for {
		switch e := s.PollEvent().(type) {
		case *tcell.EventResize:
			fmt.Println(e.Size())
		case *tcell.EventKey:
			fmt.Println(e.Name(), e.Key(), string(e.Rune()), e.Modifiers())
		case *tcell.EventMouse:
			x, y := e.Position()
			fmt.Println("mouse", x, y, e.Buttons(), e.Modifiers())
		case *tcell.EventInterrupt:
			fmt.Println(e.Data())
			s.Fini()
			fmt.Println(s.PollEvent() == nil)
			return
		}
	}
}
