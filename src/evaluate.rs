// Poker hand evaluation ported from pokerstove's CardSet.cpp
// Copyright (c) 2012 Andrew Prock. All rights reserved.

use crate::game::{RANK_COUNT, Suit};
use crate::poker_evaluation_tables::{
    BOT_RANK_TABLE, N_RANKS_TABLE, STRAIGHT_TABLE, TOP_FIVE_RANKS_TABLE, TOP_RANK_TABLE,
    TOP_THREE_RANKS_TABLE,
};

const NO_PAIR: i32 = 0;
const ONE_PAIR: i32 = 1;
const TWO_PAIR: i32 = 4;
const THREE_OF_A_KIND: i32 = 5;
const STRAIGHT: i32 = 7;
const FLUSH: i32 = 8;
const FULL_HOUSE: i32 = 9;
const FOUR_OF_A_KIND: i32 = 10;
const STRAIGHT_FLUSH: i32 = 11;

const VSHIFT: i32 = 24;
const MAJOR_SHIFT: i32 = 20;
const MINOR_SHIFT: i32 = 16;

#[inline]
pub fn evaluate_high(hand: u64) -> i32 {
    let clubs = ((hand >> (0) * RANK_COUNT) as i32) & 0x1FFF;
    let diamonds = ((hand >> (1) * RANK_COUNT) as i32) & 0x1FFF;
    let hearts = ((hand >> (2) * RANK_COUNT) as i32) & 0x1FFF;
    let spades = ((hand >> (3) * RANK_COUNT) as i32) & 0x1FFF;

    let rankmask: i32 = clubs | diamonds | hearts | spades;
    let irank = rankmask as usize;

    let n_clubs = N_RANKS_TABLE[clubs as usize];
    let n_diamonds = N_RANKS_TABLE[diamonds as usize];
    let n_hearts = N_RANKS_TABLE[hearts as usize];
    let n_spades = N_RANKS_TABLE[spades as usize];

    if N_RANKS_TABLE[irank] >= 5 {
        let mut sranks = 0;
        let mut suit_index = -1;
        if n_clubs >= 5 {
            suit_index = Suit::Clubs as i32;
            sranks = clubs;
        } else if n_diamonds >= 5 {
            suit_index = Suit::Diamonds as i32;
            sranks = diamonds;
        } else if n_hearts >= 5 {
            suit_index = Suit::Hearts as i32;
            sranks = hearts;
        } else if n_spades >= 5 {
            suit_index = Suit::Spades as i32;
            sranks = spades;
        }
        if suit_index >= 0 {
            let strval = STRAIGHT_TABLE[sranks as usize] as i32;
            if strval > 0 {
                return (STRAIGHT_FLUSH << VSHIFT) ^ strval << MAJOR_SHIFT;
            } else {
                return (FLUSH << VSHIFT) ^ (TOP_FIVE_RANKS_TABLE[sranks as usize] as i32);
            }
        }
        let strval = STRAIGHT_TABLE[rankmask as usize] as i32;
        if strval > 0 {
            return (STRAIGHT << VSHIFT) ^ (strval << MAJOR_SHIFT);
        }
    }

    let ncards = n_clubs + n_diamonds + n_hearts + n_spades;
    let ndups = ncards - N_RANKS_TABLE[irank];

    if ndups == 0 {
        return (NO_PAIR << VSHIFT) ^ (TOP_FIVE_RANKS_TABLE[irank] as i32);
    } else if ndups == 1 {
        let two_mask = (rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)) as usize;
        let topind = TOP_RANK_TABLE[two_mask];
        let kickers = TOP_THREE_RANKS_TABLE[(rankmask ^ (0x01 << topind)) as usize] as i32;
        return (ONE_PAIR << VSHIFT) ^ ((topind as i32) << MAJOR_SHIFT) ^ kickers;
    } else if ndups == 2 {
        let two_mask = (rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)) as usize;

        if two_mask > 0 {
            let topind = TOP_RANK_TABLE[two_mask];
            let botind = BOT_RANK_TABLE[two_mask];
            let kicker = TOP_RANK_TABLE[(rankmask as usize) ^ two_mask];
            if kicker >= 0 {
                return (TWO_PAIR << VSHIFT)
                    ^ ((topind as i32) << MAJOR_SHIFT)
                    ^ ((botind as i32) << MINOR_SHIFT)
                    ^ (0x01 << kicker);
            }
            return (TWO_PAIR << VSHIFT)
                ^ ((topind as i32) << MAJOR_SHIFT)
                ^ ((botind as i32) << MINOR_SHIFT);
        } else {
            let three_mask = (((clubs & diamonds) | (hearts & spades))
                & ((clubs & hearts) | (diamonds & spades))) as usize;
            let topind = TOP_RANK_TABLE[three_mask];
            let kickers = rankmask ^ (0x01 << topind);
            let mut kbits = 0;
            if kickers > 0 {
                kbits = 0x01 << TOP_RANK_TABLE[kickers as usize];
            }
            if kbits >= 0 && ((kickers ^ kbits) > 0) {
                kbits ^= 0x01 << TOP_RANK_TABLE[(kickers ^ kbits) as usize];
            }
            return (THREE_OF_A_KIND << VSHIFT) ^ ((topind as i32) << MAJOR_SHIFT) ^ kbits;
        }
    } else {
        let four_mask = (clubs & diamonds & hearts & spades) as usize;
        if four_mask > 0 {
            let topind = TOP_RANK_TABLE[four_mask];
            let mut kicker = rankmask;
            kicker ^= 0x01 << topind;
            kicker = TOP_RANK_TABLE[kicker as usize] as i32;

            if kicker >= 0 {
                return (FOUR_OF_A_KIND << VSHIFT)
                    ^ ((topind as i32) << MAJOR_SHIFT)
                    ^ (0x01 << kicker);
            } else {
                return (FOUR_OF_A_KIND << VSHIFT) ^ ((topind as i32) << MAJOR_SHIFT);
            }
        }

        let two_mask = (rankmask ^ (clubs ^ diamonds ^ hearts ^ spades)) as usize;
        if N_RANKS_TABLE[two_mask] != ndups {
            let three_mask = (((clubs & diamonds) | (hearts & spades))
                & ((clubs & hearts) | (diamonds & spades))) as usize;
            let topind = TOP_RANK_TABLE[three_mask];
            if two_mask > 0 {
                let botind = TOP_RANK_TABLE[two_mask];
                return (FULL_HOUSE << VSHIFT)
                    ^ ((topind as i32) << MAJOR_SHIFT)
                    ^ ((botind as i32) << MINOR_SHIFT);
            } else {
                let botind = TOP_RANK_TABLE[three_mask ^ 0x01 << topind];
                return (FULL_HOUSE << VSHIFT)
                    ^ ((topind as i32) << MAJOR_SHIFT)
                    ^ ((botind as i32) << MINOR_SHIFT);
            }
        }

        let topind = TOP_RANK_TABLE[two_mask];
        let botind = TOP_RANK_TABLE[two_mask ^ 0x01 << topind];
        let mut kicker = rankmask ^ 0x01 << topind ^ 0x01 << botind;
        kicker = TOP_RANK_TABLE[kicker as usize] as i32;
        if kicker >= 0 {
            return (TWO_PAIR << VSHIFT)
                ^ ((topind as i32) << MAJOR_SHIFT)
                ^ ((botind as i32) << MINOR_SHIFT)
                ^ (0x01 << kicker);
        } else {
            return (TWO_PAIR << VSHIFT)
                ^ ((topind as i32) << MAJOR_SHIFT)
                ^ ((botind as i32) << MINOR_SHIFT);
        }
    }
}
