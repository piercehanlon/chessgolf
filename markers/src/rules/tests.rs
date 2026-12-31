use super::*;

fn perft(fen: &str, depth: u32) -> u64 {
    Position::from_fen(fen).unwrap().perft(depth)
}

#[test]
fn perft_start() {
    assert_eq!(Position::start().perft(4), 197_281);
}

#[test]
fn perft_kiwipete() {
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    assert_eq!(perft(fen, 3), 97_862);
}

#[test]
fn perft_position_3() {
    assert_eq!(
        perft("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4),
        43_238
    );
}

#[test]
fn perft_position_4() {
    let fen = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
    assert_eq!(perft(fen, 3), 9_467);
}

#[test]
fn perft_position_5() {
    let fen = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
    assert_eq!(perft(fen, 3), 62_379);
}

fn play(game: &mut Game, moves: &str) {
    for m in moves.split_whitespace() {
        game.play(m).unwrap();
    }
}

fn from_start() -> Game {
    Game::from_fen(&Position::start().to_fen()).unwrap()
}

#[test]
fn start_position_counts_towards_repetition_and_five_ends_the_game() {
    let mut game = from_start();
    let cycle = "g1f3 g8f6 f3g1 f6g8";
    play(&mut game, cycle);
    assert_eq!(game.repetitions(), 2);
    play(&mut game, cycle);
    assert_eq!(game.repetitions(), 3);
    assert!(game.repetition_claim());
    play(&mut game, cycle);
    play(&mut game, cycle);
    assert_eq!(game.outcome(), Outcome::FivefoldRepetition);
}

#[test]
fn lost_castling_right_makes_a_different_position() {
    let mut game = from_start();
    play(&mut game, "g1f3 g8f6 h1g1 h8g8 g1h1 g8h8");
    // The same squares as after the first two moves, with fewer rights.
    assert_eq!(game.repetitions(), 1);
}

#[test]
fn en_passant_counts_only_when_legal() {
    // No black pawn can take on e3, so the position recurs.
    let mut game = from_start();
    play(&mut game, "e2e4 g8f6 g1f3 f6g8 f3g1");
    assert_eq!(game.repetitions(), 2);
    // Here the capture on d6 is legal at first, so the later position differs.
    let mut game = from_start();
    play(&mut game, "e2e4 a7a6 e4e5 d7d5 g1f3 g8f6 f3g1 f6g8");
    assert_eq!(game.repetitions(), 1);
    // A pinned pawn cannot take en passant, so the right does not count.
    let mut game = Game::from_fen("8/8/8/8/k2p3R/8/4P3/4K3 w - - 0 1").unwrap();
    play(&mut game, "e2e4 a4a5 e1d1 a5a4 d1e1");
    assert_eq!(game.repetitions(), 2);
}

#[test]
fn fifty_and_seventy_five_moves() {
    let fen = |n: u32| format!("4k3/8/8/8/8/8/8/R3K3 w - - {n} 80");
    let mut game = Game::from_fen(&fen(99)).unwrap();
    assert!(!game.fifty_move_claim());
    play(&mut game, "a1a2");
    assert!(game.fifty_move_claim());
    let mut game = Game::from_fen(&fen(149)).unwrap();
    assert_eq!(game.outcome(), Outcome::Ongoing);
    play(&mut game, "a1a2");
    assert_eq!(game.outcome(), Outcome::SeventyFiveMoves);
}

#[test]
fn a_pawn_move_resets_the_count_and_mate_comes_first() {
    let mut game = Game::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 99 80").unwrap();
    play(&mut game, "e2e3");
    assert_eq!(game.position().halfmove(), 0);
    let mut game = Game::from_fen("7k/8/6K1/8/8/8/8/R7 w - - 149 90").unwrap();
    play(&mut game, "a1a8");
    assert_eq!(game.outcome(), Outcome::Checkmate(Side::White));
}

#[test]
fn dead_positions() {
    let dead = |fen: &str| analyse(&Position::from_fen(fen).unwrap(), 200_000).dead();
    assert_eq!(dead("4k3/8/8/8/8/8/8/4K1N1 w - - 0 1"), Some(true));
    // Two knights can mate with help.
    assert_eq!(dead("7k/8/6K1/4N3/8/8/8/5N2 w - - 0 1"), Some(false));
    // A locked wall of pawns.
    assert_eq!(
        dead("4k3/8/8/p1p1p1p1/P1P1P1P1/8/8/4K3 w - - 0 1"),
        Some(true)
    );
}
