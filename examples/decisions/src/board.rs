use super::Player;

const TILES: [&str; 4] = ["amber", "jade", "opal", "ruby"];
const POINTS: [[i64; 2]; 4] = [[4, 1], [1, 5], [3, 2], [2, 1]];
const WIN: i64 = 7;

#[derive(Clone, PartialEq, Debug)]
struct Board {
    score: [i64; 2],
    free: [bool; 4],
    turn: usize,
}

impl Board {
    fn over(&self) -> bool {
        self.score.iter().any(|&s| s >= WIN) || !self.free.contains(&true)
    }

    fn play(&mut self, seat: usize, tile: &str) -> bool {
        let Some(i) = TILES.iter().position(|&id| id == tile) else {
            return false;
        };
        if self.over() || self.turn != seat || !self.free[i] {
            return false;
        }
        self.free[i] = false;
        self.score[seat] += POINTS[i][seat];
        self.turn = 1 - seat;
        true
    }

    fn choose(&self, cpu: &mut Player, opponent: &str) -> String {
        let us = self.turn;
        let them = 1 - us;
        // Only the adaptive seat uses denial as a utility term.
        let pressure = cpu
            .kernel
            .adaptation
            .estimate(cpu.who, &format!("pressure/{opponent}"))
            .unwrap_or(500);
        for (i, id) in TILES.iter().enumerate() {
            cpu.see(id, "legal", self.free[i]);
            cpu.see(id, "gain", POINTS[i][us] * 100);
            cpu.see(id, "deny", POINTS[i][them] * pressure / 10);
            cpu.see(
                id,
                "win",
                i64::from(self.score[us] + POINTS[i][us] >= WIN) * 1000,
            );
            cpu.see(
                id,
                "block",
                i64::from(self.score[them] + POINTS[i][them] >= WIN) * 1000,
            );
        }
        cpu.choose()
    }

    // Blue can learn only after the board commits the final move.
    fn teach_blue(&self, blue: &mut Player, opponent: &str, result: &str) -> Option<i64> {
        if !self.over() || self.score[0] == self.score[1] {
            return None;
        }
        let loss = self.score[0] < self.score[1];
        blue.kernel
            .adaptation
            .adapt(
                &format!("respond/{opponent}"),
                blue.who,
                result,
                i64::from(loss) * 1000,
                true, // The final score is public in this game.
            )
            .unwrap()
    }
}

pub fn run() {
    let weights = [("gain", 1000), ("win", 2000), ("block", 1000)];
    let mut seats = [
        Player::new("blue", &TILES, &weights),
        Player::new("red", &TILES, &weights),
    ];
    let mut board = Board {
        score: [2, 2],
        free: [true; 4],
        turn: 0,
    };
    let mut greedy = Player::new("greedy", &TILES, &[("gain", 1000)]);
    let opening = board.choose(&mut greedy, "red");
    assert_eq!(opening, "amber");
    let mut moves = Vec::new();
    while !board.over() {
        let seat = board.turn;
        let opponent = seats[1 - seat].who;
        let tile = board.choose(&mut seats[seat], opponent);
        let before = board.clone();
        assert!(!board.play(1 - seat, &tile));
        assert_eq!(board, before);
        assert!(board.play(seat, &tile));
        let after = board.clone();
        assert!(!board.play(1 - seat, &tile));
        assert_eq!(board, after);
        moves.push(tile);
    }
    println!("Draft {moves:?}, score {:?}", board.score);
    assert_eq!(moves, ["jade", "amber", "opal", "ruby"]);
    assert_eq!(board.score, [6, 4]);

    // Same position, different policy. Taking four points leaves Red a win.
    let mut replay = Board {
        score: [2, 2],
        free: [true; 4],
        turn: 0,
    };
    assert!(replay.play(0, &opening));
    let mut red = Player::new("red", &TILES, &weights);
    let reply = replay.choose(&mut red, greedy.who);
    assert_eq!(reply, "jade");
    assert!(replay.play(1, &reply));
    assert!(replay.over());
    assert_eq!(replay.score, [6, 7]);
    assert!(!replay.play(0, "opal"));
    println!("Greedy replay: amber, {reply}, score {:?}", replay.score);
}

// Same seat across matches. Only a finished, public match can teach it.
pub fn adapt() {
    use animus::agency::AdaptationRule;
    let mut blue = Player::new(
        "blue",
        &TILES,
        &[("gain", 1000), ("win", 2000), ("deny", 1000)],
    );
    // Fixed roster. The opponent is a public player ID, independent of seat.
    for opponent in ["red", "stranger"] {
        blue.kernel.adaptation.register_rule(AdaptationRule {
            rule_id: format!("respond/{opponent}"),
            target_field: format!("pressure/{opponent}"),
            min_value: 0,
            max_value: 1000,
            learning_rate: 250,
        });
    }
    assert_eq!(
        blue.kernel
            .adaptation
            .adapt("respond/red", blue.who, "private", 1000, false)
            .unwrap_err()
            .code,
        nexus::ErrorCode::NotAuthorised
    );
    let opening = Board {
        score: [2, 2],
        free: [true; 4],
        turn: 0,
    };
    let mut estimates = vec![];
    let mut red = Player::new("red", &TILES, &[("gain", 1000), ("win", 2000)]);
    for result in ["match1", "match2", "match3"] {
        let mut game = opening.clone();
        let tile = game.choose(&mut blue, red.who);
        assert_eq!(tile, "amber");
        assert!(game.play(0, &tile));
        assert_eq!(game.teach_blue(&mut blue, red.who, result), None);
        // The opponent exploits the opening. Learn only after the board accepts it.
        let reply = game.choose(&mut red, blue.who);
        assert_eq!(reply, "jade");
        assert!(game.play(1, &reply));
        assert!(game.over() && game.score[1] >= WIN);
        estimates.push(game.teach_blue(&mut blue, red.who, result).unwrap());
        assert_eq!(game.teach_blue(&mut blue, red.who, result), None);
    }
    assert_eq!(estimates, [625, 718, 788]);
    let revised = opening.choose(&mut blue, red.who);
    assert_eq!(revised, "jade");
    // Even when Red has no immediate win, Blue now competes for Red's best tile.
    let early = Board {
        score: [2, 0],
        ..opening.clone()
    };
    let mut fresh = Player::new(
        "fresh",
        &TILES,
        &[("gain", 1000), ("win", 2000), ("deny", 1000)],
    );
    let untrained = early.choose(&mut fresh, red.who);
    let familiar = early.choose(&mut blue, red.who);
    let stranger = early.choose(&mut blue, "stranger");
    assert_eq!(untrained, "amber");
    assert_eq!(familiar, "jade");
    assert_eq!(stranger, "amber");
    assert_eq!(early.choose(&mut blue, red.who), familiar);
    println!(
        "Early board: fresh {untrained}, against Red {familiar}, against a stranger {stranger}."
    );
    // A successful scoring game moves the estimate back toward zero.
    let mut late = Board {
        score: [3, 2],
        ..opening.clone()
    };
    let winning_move = late.choose(&mut blue, red.who);
    assert!(late.play(0, &winning_move));
    assert!(late.over() && late.score[0] >= WIN);
    let eased = late.teach_blue(&mut blue, red.who, "match4").unwrap();
    assert_eq!(eased, 591);
    assert_eq!(early.choose(&mut blue, red.who), "amber");
    println!(
        "Pressure 500 -> {estimates:?}. Blue contests {revised}. After winning: {eased}, amber."
    );
}
