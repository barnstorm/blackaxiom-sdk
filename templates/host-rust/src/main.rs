//! A host over the BlackAxiom session: open an export, step it, carry out what is the host's, save and load.
//!
//!     scribe export ../../examples/warehouse
//!     cargo run -- ../../examples/warehouse/dist
//!
//! The session owns the order of a tick and the contract between the parts. The host owns the loop, the input, what is
//! shown, and whatever it claims. It never writes world state: it submits commands and reads receipts.

use animus::decision::{DecisionAnswer, DecisionRequest};
use blackaxiom_host::Session;
use nexus::{json, Value};
use std::collections::BTreeMap;

const WORLD_ID: &str = "warehouse";
const GRAPHS: [&str; 1] = ["wh:shortage_followup"];
const HOST: &str = "host:view";

type Outcome<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn parse(text: &str) -> Outcome<Value> {
    Ok(json::parse(text).map_err(|e| e.message)?)
}

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_list).unwrap_or(&[])
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn open(dir: &str) -> Outcome<Session> {
    let graphs: Vec<String> = GRAPHS.iter().map(|g| g.to_string()).collect();
    // `None`: EDICT fills the world slot. `Some(Box::new(world))`, with a type that implements `HostWorld`, puts your
    // own world there instead.
    let mut s = Session::open(dir, WORLD_ID, 1, None, &graphs).map_err(|e| e.message)?;
    // For a project that has `perceive_setup`, here and not after the first tick: s.perceive_setup()
    // Send each actor's action to the world as the world action its definition names in `performs`.
    s.set_action_route("performs").map_err(|e| e.message)?;
    // Only for a project whose decision profiles name this provider.
    #[cfg(feature = "oracle")]
    s.register_oracle_provider("oracle:reference").map_err(|e| e.message)?;
    Ok(s)
}

/// Optional: the game chooses. Candidates come in the engine's own order, so `Choose(0)` is what the engine would do.
/// With no decision point set the engine chooses, and a request from the narrative to an actor is declined.
fn choose(request: &DecisionRequest) -> DecisionAnswer {
    match request {
        DecisionRequest::Narrative { .. } => DecisionAnswer::Decline,
        _ => DecisionAnswer::Choose(0),
    }
}

/// Reports an action the host carried out, under the lease it was given to the host with.
fn report(s: &mut Session, intent: &Value, receipt: &Value) -> Outcome<()> {
    let ok = text(receipt, "status") == "completed";
    let epoch = intent.get("epoch").and_then(Value::as_int).unwrap_or(0) as u64;
    let code = if ok { "OK" } else { text(receipt, "code") };
    s.report_outcome_as(text(intent, "id"), text(intent, "executor"), epoch, ok, code, Value::Null).map_err(|e| e.message)?;
    println!("tick {} host reports {} by {}: {code}", s.tick(), text(intent, "action"), text(intent, "actor"));
    Ok(())
}

fn terminal(receipt: &Value) -> bool {
    matches!(text(receipt, "status"), "completed" | "failed" | "rejected" | "cancelled" | "expired")
}

/// Rebuild the executor's waiting list once from the restored session. An unsubmitted action still
/// belongs to the physical executor. A submitted one must never be performed a second time.
fn recover(s: &mut Session) -> Outcome<BTreeMap<String, Value>> {
    let held = s.host_intents();
    let by_id: BTreeMap<_, _> = held.as_list().unwrap_or(&[]).iter().map(|i| (text(i, "id"), i)).collect();
    let mut pending = BTreeMap::new();
    for receipt in s.host_intent_receipts().as_list().unwrap_or(&[]) {
        let id = text(receipt, "operation_id");
        let intent = *by_id.get(id).ok_or("receipt without a held intent")?;
        if terminal(receipt) {
            report(s, intent, receipt)?;
        } else {
            pending.insert(id.to_owned(), intent.clone());
        }
    }
    Ok(pending)
}

/// One tick, then what is the host's to carry out. `at_world` holds the claimed actors' intents the world has taken and
/// not yet answered, by id.
fn tick(s: &mut Session, at_world: &mut BTreeMap<String, Value>) -> Outcome<()> {
    let done = s.step_tick(s.tick() + 1, 1000).map_err(|e| e.message)?;
    for e in list(&done, "world_events") {
        println!("tick {} {} {}", s.tick(), text(e, "type"), e.get("payload").map(json::encode).unwrap_or_default());
    }

    // The world's final answers to what the host submitted. Queued is not done: only these say what happened.
    for receipt in list(&done, "host_receipts") {
        if !terminal(receipt) {
            continue;
        }
        if let Some(intent) = at_world.remove(text(receipt, "operation_id")) {
            report(s, &intent, receipt)?;
        }
    }

    // New actions of the actors this host has claimed. Show each one. When it has happened on screen, hand it to the
    // world as the actor's own, under the lease it came with. One that did not happen on screen (the way was blocked)
    // is not submitted: report it with ok = false and your own code, and the actor thinks again.
    for intent in s.host_intents().as_list().unwrap_or(&[]).to_vec() {
        let id = text(&intent, "id").to_string();
        if at_world.contains_key(&id) {
            continue;
        }
        let command = Value::map([("intent", id.as_str().into()), ("executor", text(&intent, "executor").into()), ("epoch", intent.get("epoch").cloned().unwrap_or(Value::Null))]);
        let receipt = s.submit(&command).map_err(|e| e.message)?;
        if terminal(&receipt) {
            report(s, &intent, &receipt)?;
        } else {
            at_world.insert(id, intent);
        }
    }

    // What the narrative asks of the host itself: do it, then say how it went.
    for request in s.host_requests().as_list().unwrap_or(&[]).to_vec() {
        println!("tick {} the narrative asks the host for {}", s.tick(), text(&request, "action_type"));
        s.report_outcome(text(&request, "request_id"), true, "OK").map_err(|e| e.message)?;
    }
    Ok(())
}

fn main() -> Outcome<()> {
    let dir = std::env::args().nth(1).ok_or("usage: host <export folder>")?;
    let mut s = open(&dir)?;
    s.set_decision_point(Box::new(choose)).map_err(|e| e.message)?;
    s.claim("agent:wren", HOST).map_err(|e| e.message)?;

    let mut at_world = BTreeMap::new();
    tick(&mut s, &mut at_world)?;
    let receipt = s.submit(&parse(r#"{"type": "wh:pick", "params": {"target": "bay:shelf", "quantity": 3}}"#)?).map_err(|e| e.message)?;
    println!("picked: {}", text(&receipt, "status"));
    for _ in 0..7 {
        tick(&mut s, &mut at_world)?;
        if !at_world.is_empty() {
            break;
        }
    }
    assert_eq!(at_world.len(), 1, "save while the carry is waiting for the world");

    // Re-register code, then recover from the checkpoint alone before the first dispatch.
    let save = s.save().map_err(|e| e.message)?;
    let (mut again, _) = Session::load(&dir, WORLD_ID, &save, None, false).map_err(|e| e.message)?;
    again.set_decision_point(Box::new(choose)).map_err(|e| e.message)?;
    let mut at_world_again = recover(&mut again)?;
    assert_eq!(at_world_again, at_world);
    for _ in 0..4 {
        tick(&mut s, &mut at_world)?;
        tick(&mut again, &mut at_world_again)?;
    }
    assert_eq!(s.state_hashes(), again.state_hashes(), "the loaded session is the same session");
    assert!(at_world_again.is_empty() && again.host_intent_receipts().as_list().unwrap().is_empty());

    let q = parse(r#"{"kind": "entity_attr", "entity_id": "bay:shelf", "key": "short"}"#)?;
    println!("is the shelf short? {}", json::encode(&s.query("world", &q).map_err(|e| e.message)?));
    Ok(())
}
