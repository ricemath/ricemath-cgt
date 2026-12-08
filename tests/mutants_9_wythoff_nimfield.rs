//! Mutation review 9: public results at places named in `docs/mutants/9-wythoff-nimfield.md`.
//!
//! The reference is the game rules (a search over all moves), not the formulas of the code.

use ricemath_cgt::{is_wythoff_p_position, wythoff_winning_move};

const N: usize = 40;

// Destinations of one move: cut one heap, or cut both by the same amount.
fn moves(a: usize, b: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..a)
        .map(move |x| (x, b))
        .chain((0..b).map(move |y| (a, y)))
        .chain((1..=a.min(b)).map(move |d| (a - d, b - d)))
}

#[test]
fn wythoff_choice_matches_game_search() {
    // `lost[a][b]`: no move reaches a position that is lost for the player to move.
    let mut lost = [[false; N]; N];
    for a in 0..N {
        for b in 0..N {
            let best = moves(a, b)
                .filter(|&(x, y)| lost[x][y])
                .max_by_key(|&(x, y)| (x + y, x))
                .map(|(x, y)| (x as u64, y as u64));
            let (u, v) = (a as u64, b as u64);
            assert_eq!(wythoff_winning_move(u, v), best, "({a}, {b})");
            assert_eq!(is_wythoff_p_position(u, v), best.is_none(), "({a}, {b})");
            lost[a][b] = best.is_none();
        }
    }
}
