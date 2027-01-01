package conf

type spot struct{ X, Y int }

var Spots = []spot{{1, 2}, {3, 4}}

var Named = named()

func named() []spot { return []spot{{5, 6}} }

func Made() []spot { return []spot{{7, 8}} }

func Count(all []spot) int { return len(all) }
