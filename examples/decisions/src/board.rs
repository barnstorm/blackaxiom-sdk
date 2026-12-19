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

    fn choose(&self, cpu: &mut Player) -> String {
        let us = self.turn;
        let them = 1 - us;
        for (i, id) in TILES.iter().enumerate() {
            cpu.see(id, "legal", self.free[i]);
            cpu.see(id, "gain", POINTS[i][us] * 100);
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
    assert_eq!(board.choose(&mut greedy), "amber");
    let mut moves = Vec::new();
    while !board.over() {
        let seat = board.turn;
        let tile = board.choose(&mut seats[seat]);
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
    assert!(replay.play(0, "amber"));
    let mut red = Player::new("red", &TILES, &weights);
    let reply = replay.choose(&mut red);
    assert_eq!(reply, "jade");
    assert!(replay.play(1, &reply));
    assert!(replay.over());
    assert_eq!(replay.score, [6, 7]);
    assert!(!replay.play(0, "opal"));
    println!("Greedy replay: amber, {reply}, score {:?}", replay.score);
}
