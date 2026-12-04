package day1

import (
	"cmp"
	"maps"
	"slices"
	"strconv"
)

type DayOne struct {
	orderedNumbers []int
}

func NewDayOne(lines []string) *DayOne {
	occurences := make(map[int]int)

	for _, line := range lines {
		number, err := strconv.ParseInt(line, 10, 32)
		if err != nil {
			// in theory it should not fail
			continue
		}
		if _, exists := occurences[int(number)]; exists {
			occurences[int(number)] += 1
		} else {
			occurences[int(number)] = 0
		}
	}

	keys := slices.Collect(maps.Keys(occurences))

	slices.SortFunc(keys, func(a, b int) int {
		return cmp.Compare(occurences[a], occurences[b])
	})

	return &DayOne{
		orderedNumbers: keys,
	}
}

func (d *DayOne) PartOne() int {
	top3 := d.orderedNumbers[len(d.orderedNumbers)-3:]
	sum := 1
	for _, num := range top3 {
		sum *= num
	}
	return sum
}

func (d *DayOne) PartTwo() int {
	bottom3 := d.orderedNumbers[:3]
	sum := 1
	for _, num := range bottom3 {
		sum *= num
	}
	return sum
}
