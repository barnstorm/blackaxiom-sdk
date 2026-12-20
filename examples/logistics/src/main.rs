//! A host for the freight hub: the same content as `scribe run`, without SCRIBE, OMEN or ORACLE.
//!
//!     scribe export ../../examples/logistics
//!     cargo run
//!     cargo run -- 25
//!
//! One run of this program is two dispatch rounds. The first round uses the priorities the project declared,
//! which the host reads from the world rather than assuming (in this project south 20 over north 10, so the
//! parcel goes south). The second round raises north's priority to the number on the command line: any number
//! at or above south's declared priority sends the parcel north and any number below it leaves it south, and
//! with equal priorities the engine's own order serves north first. Both rounds check, at every tick, that the
//! hub and the two depots still hold one parcel between them, and that the depot that lost asks for the next
//! shipment. The program exits nonzero when a parcel is lost, the wrong depot is served, or the loser stays
//! quiet.
//!
//! Who owns what:
//!
//! - EDICT owns the parcels, the accounts, the priorities and the refusals. Nothing moves except by the world
//!   action `logistics:replenish`, which refuses a depot that is not short, a hub with no parcel, and a closed
//!   window. [authored]
//! - ANIMUS owns the choice. The dispatcher reads the public board through the project's perception rules and
//!   ranks the short depots by the priority it believes; the loser wants a place in the next round. [authored]
//! - This host owns the clock, the input and the reading: it opens the dispatch window, posts one priority of
//!   its own, steps the ticks and reads the balances through the session. [supplied by the game]
//! - No chooser in the host, no OMEN, no ORACLE: their slots are empty. A game that already knows which depot
//!   it wants to serve can skip ANIMUS and submit `logistics:replenish` itself; a game that wants a story
//!   about a lost contract can add OMEN. [left out]

use blackaxiom_host::Session;
use nexus::{json, Value};

const WORLD_ID: &str = "logistics";
const RESOURCE: &str = "logistics:parcel";
/// The hub and the two depots: the accounts that hold the parcels between them.
const ACCOUNTS: [&str; 3] = ["account:hub:dispatch", "account:depot:north", "account:depot:south"];
const NORTH: &str = "depot:north";
const SOUTH: &str = "depot:south";
/// The run stops here: the window opens at tick 2, the dispatcher decides at tick 3, the loser queues at tick 4.
const UNTIL: i64 = 6;

type Outcome<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_list).unwrap_or(&[])
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// How much of the resource one account holds, read through the contract like any host reads it.
fn held(s: &Session, account: &str) -> Outcome<i64> {
    let query = Value::map([("kind", "balance".into()), ("account", account.into()), ("resource", RESOURCE.into())]);
    let answer = s.query("world", &query).map_err(|e| e.message)?;
    let held = list(&answer, "items")
        .first()
        .and_then(|i| i.get("balance"))
        .and_then(Value::as_int)
        .ok_or(format!("{account}: the world did not answer the balance query"))?;
    Ok(held)
}

/// One attribute of one entity, read through the contract.
fn attribute(s: &Session, entity: &str, key: &str) -> Outcome<Value> {
    let query = Value::map([("kind", "entity_attr".into()), ("entity_id", entity.into()), ("key", key.into())]);
    let answer = s.query("world", &query).map_err(|e| e.message)?;
    let value = list(&answer, "items").first().and_then(|i| i.get("value").cloned()).ok_or(format!("{entity}.{key}: the world holds no value"))?;
    Ok(value)
}

/// The hub, the north depot and the south depot together hold exactly one parcel, or the round is wrong.
fn conserved(s: &Session, tick: i64) -> Outcome<()> {
    let held = ACCOUNTS.iter().map(|a| held(s, a)).collect::<Result<Vec<_>, _>>()?;
    let total: i64 = held.iter().sum();
    println!("tick {tick} hub {} north {} south {} ({} parcel)", held[0], held[1], held[2], total);
    if total != 1 {
        return Err(format!("tick {tick}: parcels are not conserved: hub {} + north {} + south {} = {}", held[0], held[1], held[2], total).into());
    }
    Ok(())
}

/// One command from this host to the world.
fn command(s: &mut Session, id: &str, command: &str, params: Value) -> Outcome<()> {
    let c = Value::map([("id", id.into()), ("type", command.into()), ("params", params)]);
    let receipt = s.submit(&c).map_err(|e| e.message)?;
    println!("{} submitted, the world says {}", id, text(&receipt, "status"));
    Ok(())
}

/// One tick of the session: what the world committed, what it answered the host, and the parcels it still holds.
fn tick(s: &mut Session) -> Outcome<()> {
    let report = s.step_tick(s.tick() + 1, 1000).map_err(|e| e.message)?;
    for e in list(&report, "world_events") {
        println!("tick {} {} {}", s.tick(), text(e, "type"), json::encode(e.get("payload").unwrap_or(&Value::Null)));
    }
    for r in list(&report, "host_receipts") {
        println!("tick {} the world answered {} with {}", s.tick(), text(r, "operation_id"), text(r, "status"));
    }
    conserved(s, s.tick())
}

/// One dispatch round: open the window, raise north's priority when the round has one, step to the end,
/// and return the depot that received the parcel. `priority` is `None` for the declared priorities.
fn round(dir: &str, label: &str, priority: Option<i64>) -> Outcome<&'static str> {
    let mut s = Session::open(dir, WORLD_ID, 1, None, &[]).map_err(|e| e.message)?;
    // The project says `perceive_setup`: the actors see the world as it was set up before the first tick.
    s.perceive_setup().map_err(|e| e.message)?;
    // Each actor's action goes to the world as the world action its definition names in `performs`.
    s.set_action_route("performs").map_err(|e| e.message)?;
    // The priorities as this export declares them, read before anything changes them.
    let north_declared = attribute(&s, NORTH, "priority")?.as_int().ok_or(format!("{NORTH}: the priority is not a number"))?;
    let south_declared = attribute(&s, SOUTH, "priority")?.as_int().ok_or(format!("{SOUTH}: the priority is not a number"))?;
    println!("{label}: the world declares north {north_declared} and south {south_declared}");
    conserved(&s, s.tick())?;

    // The host's own two acts: the window is the game's clock, the priority is the game's input.
    let params = Value::map([("entity", "hub:dispatch".into()), ("key", "window".into()), ("value", true.into())]);
    command(&mut s, "host:window", "core:set_attr", params)?;
    if let Some(p) = priority {
        let params = Value::map([("entity", NORTH.into()), ("key", "priority".into()), ("value", p.into())]);
        command(&mut s, "host:priority", "core:set_attr", params)?;
    }
    while s.tick() < UNTIL {
        tick(&mut s)?;
    }

    // Who received it, and who therefore asks for the next shipment.
    let (north, south) = (held(&s, "account:depot:north")?, held(&s, "account:depot:south")?);
    let winner = if north == 1 { NORTH } else if south == 1 { SOUTH } else { return Err(format!("{label}: nobody received the parcel").into()) };
    // With equal priorities the engine's own order serves north first, so the comparison is `>=`.
    let expected = match priority {
        Some(p) if p >= south_declared => NORTH,
        None if north_declared >= south_declared => NORTH,
        _ => SOUTH,
    };
    if winner != expected {
        return Err(format!("{label}: the wrong depot won: {winner} (expected {expected})").into());
    }
    let loser = if winner == NORTH { SOUTH } else { NORTH };
    let queued = attribute(&s, loser, "queued")?;
    if queued != Value::Bool(true) {
        return Err(format!("{label}: {loser} did not ask for the next shipment (queued {})", json::encode(&queued)).into());
    }
    println!("{label}: the parcel went to {winner}; {loser} asked for the next shipment");
    Ok(winner)
}

fn main() -> Outcome<()> {
    // One number on the command line: north's priority for the second round. The export folder is this
    // example's own `dist`, written by `scribe export`, unless a second argument names another one.
    let priority: i64 = match std::env::args().nth(1) {
        None => 30,
        Some(text) => text.parse().map_err(|e| format!("the first argument is north's priority, a whole number: {e}"))?,
    };
    let dir = match std::env::args().nth(2) {
        Some(dir) => dir,
        None => {
            let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("dist");
            dir.to_str().ok_or("the export folder path is not valid text")?.to_string()
        }
    };
    println!("round one: the priorities the project declares");
    round(&dir, "declared priorities", None)?;
    println!("north's priority taken from the command line: {priority}");
    round(&dir, &format!("priority {priority}"), Some(priority))?;
    println!("both rounds: one parcel conserved at every tick, the right depot served, the loser queued");
    Ok(())
}
