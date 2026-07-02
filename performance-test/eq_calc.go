// Single-file Go port of crab-poker's eq_calc (PLO equity by full enumeration).
//
// Ported from crab-poker/src/{game.rs,evaluate.rs,poker_evaluation_tables.rs}.
// Lookup tables are generated at runtime (verified bit-exact against the Rust tables).
// No external libraries (standard library only).
//
// Usage:  eq_calc <hand1> <hand2> [hand3 ...] [-- <board>]
//         each hand is e.g. AsAhKsKh (4-card PLO) or AsAhKsKhQs (5-card PLO)
package main

import (
	"fmt"
	"math/bits"
	"os"
	"strings"
)

const rankCount = 13

// hand-category constants (from evaluate.rs)
const (
	noPair        = 0
	onePair       = 1
	twoPair       = 4
	threeOfAKind  = 5
	straight      = 7
	flush         = 8
	fullHouse     = 9
	fourOfAKind   = 10
	straightFlush = 11
)

const (
	vShift     = 24
	majorShift = 20
	minorShift = 16
)

// lookup tables (generated, equal to the Rust constants)
var (
	nTbl  [8192]int
	trTbl [8192]int
	brTbl [8192]int
	t5Tbl [8192]int
	t3Tbl [8192]int
	stTbl [8192]int
)

func buildTables() {
	for m := 0; m < 8192; m++ {
		nTbl[m] = bits.OnesCount32(uint32(m))
		if m != 0 {
			trTbl[m] = 31 - bits.LeadingZeros32(uint32(m))
			brTbl[m] = bits.TrailingZeros32(uint32(m))
		} else {
			trTbl[m] = -1
			brTbl[m] = -1
		}
		t5, t3, c := 0, 0, 0
		for b := 12; b >= 0; b-- {
			if m&(1<<uint(b)) != 0 {
				if c < 5 {
					t5 |= 1 << uint(b)
				}
				if c < 3 {
					t3 |= 1 << uint(b)
				}
				c++
			}
		}
		t5Tbl[m] = t5
		t3Tbl[m] = t3
		s := 0
		for high := 12; high >= 4; high-- {
			need := 0
			for j := 0; j < 5; j++ {
				need |= 1 << uint(high-j)
			}
			if m&need == need {
				s = high
				break
			}
		}
		if s == 0 {
			wheel := (1 << 12) | (1 << 3) | (1 << 2) | (1 << 1) | (1 << 0)
			if m&wheel == wheel {
				s = 3
			}
		}
		stTbl[m] = s
	}
}

func evaluateHigh(hand uint64) int {
	clubs := int(hand) & 0x1FFF
	diamonds := int(hand>>13) & 0x1FFF
	hearts := int(hand>>26) & 0x1FFF
	spades := int(hand>>39) & 0x1FFF

	rankmask := clubs | diamonds | hearts | spades
	irank := rankmask

	nClubs := nTbl[clubs]
	nDiamonds := nTbl[diamonds]
	nHearts := nTbl[hearts]
	nSpades := nTbl[spades]

	if nTbl[irank] >= 5 {
		sranks := 0
		suitIndex := -1
		if nClubs >= 5 {
			suitIndex = 0
			sranks = clubs
		} else if nDiamonds >= 5 {
			suitIndex = 1
			sranks = diamonds
		} else if nHearts >= 5 {
			suitIndex = 2
			sranks = hearts
		} else if nSpades >= 5 {
			suitIndex = 3
			sranks = spades
		}
		if suitIndex >= 0 {
			strval := stTbl[sranks]
			if strval > 0 {
				return (straightFlush << vShift) ^ (strval << majorShift)
			}
			return (flush << vShift) ^ t5Tbl[sranks]
		}
		strval := stTbl[rankmask]
		if strval > 0 {
			return (straight << vShift) ^ (strval << majorShift)
		}
	}

	ncards := nClubs + nDiamonds + nHearts + nSpades
	ndups := ncards - nTbl[irank]

	if ndups == 0 {
		return (noPair << vShift) ^ t5Tbl[irank]
	} else if ndups == 1 {
		twoMask := rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)
		topind := trTbl[twoMask]
		kickers := t3Tbl[rankmask^(0x01<<uint(topind))]
		return (onePair << vShift) ^ (topind << majorShift) ^ kickers
	} else if ndups == 2 {
		twoMask := rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)
		if twoMask > 0 {
			topind := trTbl[twoMask]
			botind := brTbl[twoMask]
			kicker := trTbl[rankmask^twoMask]
			if kicker >= 0 {
				return (twoPair << vShift) ^ (topind << majorShift) ^
					(botind << minorShift) ^ (0x01 << uint(kicker))
			}
			return (twoPair << vShift) ^ (topind << majorShift) ^ (botind << minorShift)
		}
		threeMask := ((clubs & diamonds) | (hearts & spades)) &
			((clubs & hearts) | (diamonds & spades))
		topind := trTbl[threeMask]
		kickers := rankmask ^ (0x01 << uint(topind))
		kbits := 0
		if kickers > 0 {
			kbits = 0x01 << uint(trTbl[kickers])
		}
		if kbits >= 0 && (kickers^kbits) > 0 {
			kbits ^= 0x01 << uint(trTbl[kickers^kbits])
		}
		return (threeOfAKind << vShift) ^ (topind << majorShift) ^ kbits
	} else {
		fourMask := clubs & diamonds & hearts & spades
		if fourMask > 0 {
			topind := trTbl[fourMask]
			kicker := rankmask ^ (0x01 << uint(topind))
			kicker = trTbl[kicker]
			if kicker >= 0 {
				return (fourOfAKind << vShift) ^ (topind << majorShift) ^ (0x01 << uint(kicker))
			}
			return (fourOfAKind << vShift) ^ (topind << majorShift)
		}

		twoMask := rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)
		if nTbl[twoMask] != ndups {
			threeMask := ((clubs & diamonds) | (hearts & spades)) &
				((clubs & hearts) | (diamonds & spades))
			topind := trTbl[threeMask]
			if twoMask > 0 {
				botind := trTbl[twoMask]
				return (fullHouse << vShift) ^ (topind << majorShift) ^ (botind << minorShift)
			}
			botind := trTbl[threeMask^(0x01<<uint(topind))]
			return (fullHouse << vShift) ^ (topind << majorShift) ^ (botind << minorShift)
		}

		topind := trTbl[twoMask]
		botind := trTbl[twoMask^(0x01<<uint(topind))]
		kicker := rankmask ^ (0x01 << uint(topind)) ^ (0x01 << uint(botind))
		kicker = trTbl[kicker]
		if kicker >= 0 {
			return (twoPair << vShift) ^ (topind << majorShift) ^
				(botind << minorShift) ^ (0x01 << uint(kicker))
		}
		return (twoPair << vShift) ^ (topind << majorShift) ^ (botind << minorShift)
	}
}

// card / hand parsing
func rankOf(c byte) int {
	switch c {
	case '2':
		return 0
	case '3':
		return 1
	case '4':
		return 2
	case '5':
		return 3
	case '6':
		return 4
	case '7':
		return 5
	case '8':
		return 6
	case '9':
		return 7
	case 'T', 't':
		return 8
	case 'J', 'j':
		return 9
	case 'Q', 'q':
		return 10
	case 'K', 'k':
		return 11
	case 'A', 'a':
		return 12
	}
	return -1
}

func suitOf(c byte) int {
	switch c {
	case 'c', 'C':
		return 0
	case 'd', 'D':
		return 1
	case 'h', 'H':
		return 2
	case 's', 'S':
		return 3
	}
	return -1
}

func parseCards(s string) []uint64 {
	out := make([]uint64, 0, len(s)/2)
	for i := 0; i+1 < len(s); i += 2 {
		bit := uint64(1) << uint(rankOf(s[i])+suitOf(s[i+1])*rankCount)
		out = append(out, bit)
	}
	return out
}

var boardTriples = [10][3]int{
	{0, 1, 2}, {0, 1, 3}, {0, 1, 4}, {0, 2, 3}, {0, 2, 4},
	{0, 3, 4}, {1, 2, 3}, {1, 2, 4}, {1, 3, 4}, {2, 3, 4},
}

func handCombos(cards []uint64) []uint64 {
	out := make([]uint64, 0)
	for i := 0; i < len(cards); i++ {
		for j := i + 1; j < len(cards); j++ {
			out = append(out, cards[i]|cards[j])
		}
	}
	return out
}

func buildDeck(known uint64) []uint64 {
	deck := make([]uint64, 0, 52)
	suits := [4]int{3, 1, 2, 0} // Spades, Diamonds, Hearts, Clubs (matches Rust order)
	for _, suit := range suits {
		for rank := 0; rank < 13; rank++ {
			bit := uint64(1) << uint(rank+suit*rankCount)
			if known&bit == 0 {
				deck = append(deck, bit)
			}
		}
	}
	return deck
}

func eqCalc(hands [][]uint64, board []uint64) []float64 {
	combos := make([][]uint64, len(hands))
	var known uint64
	for i, h := range hands {
		combos[i] = handCombos(h)
		for _, b := range h {
			known |= b
		}
	}
	for _, b := range board {
		known |= b
	}
	deck := buildDeck(known)

	nhands := len(hands)
	results := make([]float64, nhands)
	boardCount := 0.0
	need := 5 - len(board)
	dn := len(deck)

	idx := make([]int, need)
	evals := make([]int, nhands)
	var encoded [5]uint64
	copy(encoded[:], board)

	for i := 0; i < need; i++ {
		idx[i] = i
	}
	done := need > dn
	for !done {
		for i := 0; i < need; i++ {
			encoded[len(board)+i] = deck[idx[i]]
		}

		var boardMasks [10]uint64
		for i := 0; i < 10; i++ {
			boardMasks[i] = encoded[boardTriples[i][0]] | encoded[boardTriples[i][1]] |
				encoded[boardTriples[i][2]]
		}

		overallMax := 0
		shares := 0.0
		winner := 0
		for h := 0; h < nhands; h++ {
			best := 0
			hc := combos[h]
			for bi := 0; bi < 10; bi++ {
				bm := boardMasks[bi]
				for _, combo := range hc {
					v := evaluateHigh(bm | combo)
					if v > best {
						best = v
					}
				}
			}
			evals[h] = best
			if best > overallMax {
				overallMax = best
				shares = 1.0
				winner = h
			} else if best == overallMax {
				shares += 1.0
			}
		}

		if shares == 1.0 {
			results[winner] += 1.0
		} else {
			for h := 0; h < nhands; h++ {
				if evals[h] == overallMax {
					results[h] += 1.0 / shares
				}
			}
		}
		boardCount += 1.0

		// advance odometer
		p := need - 1
		for p >= 0 && idx[p] == dn-need+p {
			p--
		}
		if p < 0 {
			done = true
		} else {
			idx[p]++
			for i := p + 1; i < need; i++ {
				idx[i] = idx[i-1] + 1
			}
		}
	}

	for h := 0; h < nhands; h++ {
		results[h] /= boardCount
	}
	return results
}

func main() {
	buildTables()

	args := os.Args[1:]
	boardStr := ""
	for i, a := range args {
		if a == "--" {
			if i+1 < len(args) {
				boardStr = args[i+1]
			}
			args = args[:i]
			break
		}
	}
	if len(args) < 2 {
		fmt.Fprintln(os.Stderr, "usage: eq_calc <hand1> <hand2> [hand3 ...] [-- <board>]")
		os.Exit(1)
	}

	hands := make([][]uint64, len(args))
	for i, a := range args {
		hands[i] = parseCards(a)
	}
	var board []uint64
	if boardStr != "" {
		board = parseCards(boardStr)
	}

	results := eqCalc(hands, board)
	parts := make([]string, len(results))
	for i, r := range results {
		parts[i] = fmt.Sprintf("%.16f", r)
	}
	fmt.Println(strings.Join(parts, " "))
}
