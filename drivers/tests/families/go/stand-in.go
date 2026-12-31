// A stand-in that speaks UCI and knows no chess: it sends set answers.
// Its argument says how it behaves when it is asked for a move.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
	"time"
)

func main() {
	how := "ok"
	if len(os.Args) > 1 {
		how = os.Args[1]
	}
	input := bufio.NewScanner(os.Stdin)
	for input.Scan() {
		line := input.Text()
		switch {
		case line == "uci":
			fmt.Println("id name stand-in")
			fmt.Println("uciok")
		case line == "isready":
			fmt.Println("readyok")
		case line == "quit":
			return
		case strings.HasPrefix(line, "go"):
			switch how {
			case "silence":
				for {
					time.Sleep(time.Hour)
				}
			case "crash":
				os.Exit(3)
			case "flood":
				for {
					fmt.Println("info string more")
				}
			case "wrong-ruling":
				fmt.Println("I declare checkmate")
			}
			if how == "illegal" {
				fmt.Println("bestmove a1a8")
			} else {
				fmt.Println("bestmove e7e5")
			}
		}
	}
}
