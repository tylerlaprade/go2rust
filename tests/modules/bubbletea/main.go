package main

import (
	"bytes"
	"fmt"
	"io"
	"strings"
	"time"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
)

type loaded struct{ items []string }

type model struct {
	items  []string
	cursor int
	picked map[int]bool
	log    *[]string
	width  int
}

func (m model) Init() tea.Cmd {
	return tea.Batch(func() tea.Msg { return loaded{[]string{"apple", "pear", "fig"}} }, tea.SetWindowTitle("fruit"))
}

func (m model) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case loaded:
		m.items = msg.items
	case tea.WindowSizeMsg:
		m.width = msg.Width
	case tea.KeyMsg:
		*m.log = append(*m.log, msg.String())
		switch msg.String() {
		case "down", "j":
			m.cursor = min(m.cursor+1, len(m.items)-1)
		case "up", "k":
			m.cursor = max(m.cursor-1, 0)
		case " ":
			m.picked[m.cursor] = !m.picked[m.cursor]
		case "q", "ctrl+c":
			return m, tea.Quit
		}
	}
	return m, nil
}

func (m model) View() string {
	var b strings.Builder
	for i, item := range m.items {
		mark := " "
		if m.picked[i] {
			mark = "x"
		}
		fmt.Fprintf(&b, "%s[%s] %s\n", map[bool]string{true: ">", false: " "}[i == m.cursor], mark, item)
	}
	return b.String()
}

func main() {
	var log []string
	start := model{picked: map[int]bool{}, log: &log}
	in, keys := io.Pipe()
	var out bytes.Buffer
	p := tea.NewProgram(start, tea.WithInput(in), tea.WithOutput(&out), tea.WithoutSignals())
	go func() {
		p.Send(tea.WindowSizeMsg{Width: 40, Height: 10})
		time.Sleep(300 * time.Millisecond)
		for _, k := range []string{"j", "\x1b[B", " ", "\x1b[A", " ", "k", "é", "\x01", "\x1b[1;5C", "\x1b[15~", "q"} {
			io.WriteString(keys, k)
			time.Sleep(50 * time.Millisecond)
		}
	}()
	end, err := p.Run()
	fmt.Println(err)
	fmt.Print(end.View())
	fmt.Printf("%q\n", log)
	fmt.Println(strings.Contains(out.String(), "\x1b]2;fruit\a"), strings.Contains(out.String(), "[x] fig"), strings.HasSuffix(out.String(), "\x1b[?1006l"))

	quit := tea.NewProgram(start, tea.WithInput(nil), tea.WithoutRenderer(), tea.WithOutput(io.Discard))
	go quit.Kill()
	_, err = quit.Run()
	fmt.Println(err)
	style := lipgloss.NewStyle().Border(lipgloss.RoundedBorder()).Padding(0, 1).Width(12).Align(lipgloss.Center)
	fmt.Println(lipgloss.JoinHorizontal(lipgloss.Bottom, style.Render("one\ntwo 世界"), style.Render("wrapped words here")))
	fmt.Println(lipgloss.Width("\x1b[31mred世\x1b[0m"), lipgloss.Place(9, 3, lipgloss.Right, lipgloss.Center, "x"))
}
