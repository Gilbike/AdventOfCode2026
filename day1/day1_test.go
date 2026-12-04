package day1_test

import (
	"strings"
	"testing"

	"github.com/Gilbike/advent-of-code-2026/day1"
)

const input = `57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76`

var dayOne *day1.DayOne = day1.NewDayOne(strings.Split(input, "\n"))

func TestPartOne(t *testing.T) {
	result := dayOne.PartOne()

	if result != 186276 {
		t.Errorf("result = %d, wanted = 186276", result)
	}
}

func TestPartTwo(t *testing.T) {
	result := dayOne.PartTwo()

	if result != 193050 {
		t.Errorf("result = %d, wanted = 193050", result)
	}
}
