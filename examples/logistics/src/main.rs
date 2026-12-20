//! A host for the freight hub: the same content as `scribe run`, without SCRIBE, OMEN or ORACLE.
//!
//!     scribe export ../../examples/logistics
//!     cargo run
//!     cargo run -- 25
//!
//! One run of this program is two dispatch rounds. The first uses the priorities the project declares, which the host
//! reads from the world (south 20 over north 10, so the parcel goes south). The second sets north's priority to the
//! number on the command line: at or above south's it sends the parcel north, below it leaves it south. At every tick
//! both rounds check that the hub, the mill and the two depots still hold two parcels between them. At the end they
//! check what the depot that lost did about it: one that cannot wait has bought from the mill, one that can has queued.
//! The program exits nonzero if any of that is wrong.
//!
//! Who owns what:
//!
//! - EDICT owns the parcels, the accounts, the priorities and the refusals. The hub ships through the world
//!   action `logistics:replenish`, which refuses a depot that is not short, a hub with no parcel, and a closed
//!   window. [authored]
//! - ANIMUS owns the choice. The dispatcher reads the public board through the project's perception rules and
//!   ranks the short depots by the priority it believes. The depot that lost chooses for itself. [authored]
//! - This host owns the clock, the input and the reading: it opens the dispatch window, posts one priority of
//!   its own, steps the ticks and reads the balances through the session. [supplied by the game]
//! - No chooser in the host, no OMEN, no ORACLE: their slots are empty. A game that already knows which depot
//!   it wants to serve can skip ANIMUS and submit `logistics:replenish` itself; a game that wants a story
//!   about a lost contract can add OMEN. [left out]

use blackaxiom_host::Session;
use nexus::{json, Value};

const WORLD_ID: &str = "logistics";
const RESOURCE: &str = "logistics:parcel";
/// The accounts that hold the parcels between them, and how many there are.
const ACCOUNTS: [&str; 4] = ["account:hub:dispatch", "account:supplier:mill", "account:depot:north", "account:depot:south"];
const PARCELS: i64 = 2;
const NORTH: &str = "depot:north";
const SOUTH: &str = "depot:south";
/// The run stops here: the window opens at tick 2, the dispatcher decides at tick 3, the loser answers at tick 4.
const UNTIL: i64 = 7;

type Outcome<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_list).unwrap_or(&[])
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// How much of the resource one account holds, read through the contract like any host reads it.
fn held(s: &Session, account: &str) -> Outcome<i64> {
    balance(s, account, RESOURCE)
}

fn balance(s: &Session, account: &str, resource: &str) -> Outcome<i64> {
    let query = Value::map([("kind", "balance".into()), ("account", account.into()), ("resource", resource.into())]);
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

/// The hub, the mill and the two depots together hold every parcel there is, or the round is wrong.
fn conserved(s: &Session, tick: i64) -> Outcome<()> {
    let held = ACCOUNTS.iter().map(|a| held(s, a)).collect::<Result<Vec<_>, _>>()?;
    let total: i64 = held.iter().sum();
    println!("tick {tick} hub {} mill {} north {} south {} ({total} parcels)", held[0], held[1], held[2], held[3]);
    if total != PARCELS {
        return Err(format!("tick {tick}: parcels are not conserved: hub {} + mill {} + north {} + south {} = {total}", held[0], held[1], held[2], held[3]).into());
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
/// Returns the depot the hub shipped to, in the tick it did.
fn tick(s: &mut Session) -> Outcome<Option<String>> {
    let mut shipped = None;
    let report = s.step_tick(s.tick() + 1, 1000).map_err(|e| e.message)?;
    for e in list(&report, "world_events") {
        let payload = e.get("payload").unwrap_or(&Value::Null);
        println!("tick {} {} {}", s.tick(), text(e, "type"), json::encode(payload));
        if text(e, "type") == "logistics:replenish" {
            if shipped.is_some() { return Err("two shipments in one tick".into()); }
            shipped = Some(text(payload, "target").to_string());
        }
    }
    for r in list(&report, "host_receipts") {
        println!("tick {} the world answered {} with {}", s.tick(), text(r, "operation_id"), text(r, "status"));
    }
    conserved(s, s.tick())?;
    Ok(shipped)
}

/// One dispatch round: open the window, raise north's priority when the round has one, step to the end,
/// and check who was served and what the other depot did. `priority` is `None` for the declared priorities.
fn round(dir: &str, label: &str, priority: Option<i64>) -> Outcome<()> {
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
    let mut shipments = Vec::new();
    while s.tick() < UNTIL {
        shipments.extend(tick(&mut s)?);
    }

    // Who the hub served, and what the other one did about it.
    let [winner] = shipments.as_slice() else { return Err(format!("{label}: the hub shipped {} times", shipments.len()).into()) };
    // With equal priorities the engine's own order serves north first, so the comparison is `>=`.
    let expected = match priority {
        Some(p) if p >= south_declared => NORTH,
        None if north_declared >= south_declared => NORTH,
        _ => SOUTH,
    };
    if winner != expected {
        return Err(format!("{label}: the wrong depot won: {winner} (expected {expected})").into());
    }
    if held(&s, &format!("account:{winner}"))? != 1 || held(&s, ACCOUNTS[0])? != 0 {
        return Err(format!("{label}: shipment event disagrees with the hub or winner balance").into());
    }
    let loser = if winner == NORTH { SOUTH } else { NORTH };
    // Nothing here decides for the loser. The host only knows what each reason should lead to, and checks it.
    let critical = attribute(&s, loser, "critical")? == Value::Bool(true);
    let queued = attribute(&s, loser, "queued")? == Value::Bool(true);
    let bought = held(&s, &format!("account:{loser}"))? == 1;
    if (bought, queued) != (critical, !critical) || held(&s, ACCOUNTS[1])? != i64::from(!critical) {
        return Err(format!("{label}: {loser} (cannot wait: {critical}) should have {}", if critical { "bought from the mill" } else { "queued" }).into());
    }
    let paid = if critical { 3 } else { 0 };
    if balance(&s, ACCOUNTS[1], "logistics:coin")? != paid
        || balance(&s, &format!("account:{loser}"), "logistics:coin")? != 3 - paid
        || balance(&s, &format!("account:{winner}"), "logistics:coin")? != 3
    {
        return Err(format!("{label}: the mill and depot payments do not match the purchase").into());
    }
    println!("{label}: the parcel went to {winner}; {loser} {}", if bought { "could not wait and bought from the mill" } else { "could wait and queued for the next shipment" });
    Ok(())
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
    println!("both rounds: every parcel accounted for at every tick, the right depot served, and the other acted on its own reason");
    Ok(())
}
