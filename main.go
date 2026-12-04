package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"

	"github.com/Gilbike/advent-of-code-2026/day1"
)

type DaySolution interface {
	PartOne() int
	PartTwo() int
}

func main() {
	args := os.Args

	if len(args) < 3 || len(args) > 4 {
		fmt.Println("invalid args")
		os.Exit(1)
		return
	}

	day, err := strconv.ParseInt(args[1], 10, 32)
	if err != nil {
		fmt.Println("day is not a number")
		os.Exit(1)
		return
	}

	part, err := strconv.ParseInt(args[2], 10, 32)
	if err != nil {
		fmt.Println("part is not a number")
		os.Exit(1)
		return
	}

	fileName := "input"
	if len(args) == 4 {
		fileName = "test"
	}

	content, err := os.ReadFile(fmt.Sprintf("./inputs/.%s.day%d", fileName, day))
	if err != nil {
		fmt.Printf("failed to read file: %v", err)
		os.Exit(1)
		return
	}

	lines := strings.Split(string(content), "\n")

	solutions := []DaySolution{day1.NewDayOne(lines)}

	if part == 1 {
		fmt.Printf("%d", solutions[day].PartOne())
	} else {
		fmt.Printf("%d", solutions[day].PartTwo())
	}
}
