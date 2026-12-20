use super::Player;

struct Entrance {
    id: &'static str,
    open: bool,
    // Coarse journey estimate to this shelter.
    travel: i64,
    // Sampled from two local approaches when the actor materializes.
    approaches: [(bool, i64); 2], // reachable, shelter from wind
}

fn decide(actor: &mut Player, sites: &[Entrance], local: bool) -> String {
    for site in sites {
        let cover = if local {
            site.approaches
                .iter()
                .filter(|(reachable, _)| *reachable)
                .map(|(_, cover)| *cover)
                .max()
        } else {
            Some(0)
        };
        actor.see(site.id, "legal", site.open && cover.is_some());
        actor.see(site.id, "travel", site.travel);
        actor.see(site.id, "cover", cover.unwrap_or(0));
    }
    actor.choose()
}

pub fn run() {
    let mut sites = [
        Entrance {
            id: "pier",
            open: true,
            travel: 100,
            approaches: [(true, 50), (false, 950)],
        },
        Entrance {
            id: "depot",
            open: true,
            travel: 300,
            approaches: [(true, 800), (true, 100)],
        },
    ];
    let options = sites.each_ref().map(|s| s.id);
    let mut porter = Player::new("porter", &options, &[("travel", -1000), ("cover", 1000)]);
    let mut courier = Player::new("courier", &options, &[("travel", -1000), ("cover", 100)]);
    let distant = decide(&mut porter, &sites, false);
    let near = decide(&mut porter, &sites, true);
    let urgent = decide(&mut courier, &sites, true);
    assert_eq!(distant, "pier");
    assert_eq!(near, "depot");
    assert_eq!(urgent, "pier");
    sites[1].approaches[0].0 = false;
    let revised = decide(&mut porter, &sites, true);
    assert_eq!(revised, "pier");
    // A blocked approach changes the best sample, not necessarily eligibility.
    assert_eq!(
        porter.kernel.beliefs[porter.who].get("depot", "legal"),
        true.into()
    );
    assert_eq!(
        porter.kernel.beliefs[porter.who].get("depot", "cover"),
        100_i64.into()
    );
    sites[1].approaches[1].0 = false;
    assert_eq!(decide(&mut porter, &sites, true), "pier");
    assert_eq!(
        porter.kernel.beliefs[porter.who].get("depot", "legal"),
        false.into()
    );
    sites[1].approaches[0].0 = true;
    let reopened = decide(&mut porter, &sites, true);
    assert_eq!(reopened, "depot");
    println!("Porter {distant} -> {near} -> {revised}. Courier {urgent}. Reopened: {reopened}.");
}
