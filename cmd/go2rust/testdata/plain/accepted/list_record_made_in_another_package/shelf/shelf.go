package shelf

type Shelf struct {
	Books []string
}

func (s *Shelf) Add(book string) int {
	s.Books = append(s.Books, book)
	return len(s.Books)
}
