use super::{Observation, Player, UtilityInput, UtilityTerm, Value};

// A game sensor samples one machine. Never send the diagnosis through a wall.
fn sense(actor: &mut Player, distance: i64, clear_view: bool, broken: bool) {
    let loudness = (900 - distance * 100).max(0);
    let mut report = |key: &str, source: &str, reading: i64, confidence: i64| {
        actor
            .kernel
            .push_observation(Observation {
                recipient: actor.who.into(),
                subject: "press:7".into(),
                predicate: key.into(),
                value: reading.into(),
                tick: actor.turn,
                source: source.into(),
                confidence,
                expiry_tick: Some(actor.turn + 2),
                evidence: Value::from(format!("{source}:press:7:{}", actor.turn)),
            })
            .unwrap();
    };
    if loudness >= 300 {
        report("loudness", "hearing", loudness, 600);
    }
    if clear_view && distance <= 4 && broken {
        report("visible_damage", "sight", 1000, 1000);
    }
}

fn operator(id: &'static str) -> Player {
    let mut actor = Player::with_terms(id, &["work", "inspect", "stop"], |action| {
        let key = match action {
            "work" => "work.urgency",
            "inspect" => "press:7.loudness",
            "stop" => "press:7.visible_damage",
            _ => unreachable!(),
        };
        vec![UtilityTerm {
            input: UtilityInput::Belief(key.into()),
            weight: 1000,
        }]
    });
    for action in ["work", "inspect", "stop"] {
        actor.see(action, "legal", true);
    }
    actor.see("work", "urgency", 200_i64);
    actor
}

pub fn run() {
    let mut nearby = operator("nearby");
    let mut far = operator("far");
    let mut control = operator("control");
    sense(&mut nearby, 3, false, true);
    sense(&mut control, 3, false, false);
    sense(&mut far, 8, true, true);
    assert_eq!(nearby.choose(), "inspect");
    assert_eq!(control.choose(), "inspect");
    assert_eq!(far.choose(), "work");
    // The complete evidence, including provenance, must agree in both worlds.
    assert_eq!(
        nearby.kernel.beliefs[nearby.who].beliefs(),
        control.kernel.beliefs[control.who].beliefs()
    );
    assert_eq!(
        nearby.kernel.beliefs[nearby.who].get("press:7", "visible_damage"),
        Value::Unknown
    );
    sense(&mut nearby, 3, true, true);
    sense(&mut control, 3, true, false);
    assert_eq!(nearby.choose(), "stop");
    assert_eq!(control.choose(), "inspect");
    // No more observations. Both short-lived cues expire at tick 3.
    assert_eq!(control.choose(), "work");
    assert_eq!(nearby.choose(), "work");
    for key in ["loudness", "visible_damage"] {
        assert_eq!(
            nearby.kernel.beliefs[nearby.who].get("press:7", key),
            Value::Unknown
        );
    }
    assert_eq!(
        control.kernel.beliefs[control.who].get("press:7", "loudness"),
        Value::Unknown
    );
    println!("Behind wall: inspect. In sight: stop. Distant: work. Both quiet: work.");
    bids();
}

// The auction owns the hand. Blue sees only the public bid.
struct Auction {
    red_hand: &'static str,
    bid: i64,
}

fn response(auction: &Auction) -> (String, Vec<animus::beliefs::Belief>) {
    let mut blue = Player::with_terms("blue", &["raise", "pass"], |action| {
        let key = if action == "raise" {
            "blue.limit"
        } else {
            "red.bid"
        };
        vec![UtilityTerm {
            input: UtilityInput::Belief(key.into()),
            weight: 1000,
        }]
    });
    blue.see("raise", "legal", true);
    blue.see("pass", "legal", true);
    blue.see("blue", "limit", 400_i64);
    blue.see("red", "bid", auction.bid);
    let proposal = blue.choose();
    let beliefs = &blue.kernel.beliefs[blue.who];
    assert_eq!(beliefs.get("red", "hand"), Value::Unknown);
    (proposal, beliefs.beliefs())
}

fn bids() {
    let auction = Auction {
        red_hand: "ace",
        bid: 300,
    };
    let first = response(&auction);
    assert_eq!(first.0, "raise");
    let mut control = Auction {
        red_hand: "two",
        ..auction
    };
    assert_ne!(control.red_hand, auction.red_hand);
    assert_eq!(response(&control), first);
    control.bid = 600;
    let next = response(&control);
    assert_eq!(next.0, "pass");
    println!(
        "Bid 300 with either hand: {}. Bid 600: {}.",
        first.0, next.0
    );
}
