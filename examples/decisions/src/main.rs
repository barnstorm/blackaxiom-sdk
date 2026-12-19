use animus::beliefs::Observation;
use animus::kernel::{AnimusKernel, KernelConfig};
use animus::motivation::{AgentActionDef, GoalDef, UtilityInput, UtilityTerm};
use animus::types::AgentRecord;
use animus::GoapState;
use nexus::Value;

mod board;
mod senses;
mod shelter;

fn main() {
    shelter::run();
    senses::run();
    board::run();
    board::adapt();
}

// A tiny fixed menu for each example. The game supplies observations.
// ANIMUS chooses a goal and plans one action. Only the game can apply it.
struct Player {
    kernel: AnimusKernel,
    who: &'static str,
    turn: i64,
}

impl Player {
    fn new(who: &'static str, options: &[&str], weights: &[(&str, i64)]) -> Self {
        Self::with_terms(who, options, |id| {
            weights
                .iter()
                .map(|&(key, weight)| UtilityTerm {
                    input: UtilityInput::Belief(format!("{id}.{key}")),
                    weight,
                })
                .collect()
        })
    }

    fn with_terms(
        who: &'static str,
        options: &[&str],
        terms: impl Fn(&str) -> Vec<UtilityTerm>,
    ) -> Self {
        let mut config = KernelConfig::new("decisions", 1);
        config.goal_hysteresis = 0;
        let mut kernel = AnimusKernel::new(config);
        kernel
            .create_agent(AgentRecord::new(who, "player"))
            .unwrap();
        for &id in options {
            let outcome = GoapState::from([(format!("{id}.taken").into(), true.into())]);
            let legal = GoapState::from([(format!("{id}.legal").into(), true.into())]);
            kernel.goals.push(GoalDef {
                id: format!("choose:{id}"),
                priority_class: 1,
                urgency: 100,
                preference: 0,
                obligation: 0,
                expected_benefit: 0,
                estimated_cost: 0,
                risk: 0,
                desired_state: outcome.clone(),
                min_commitment_ticks: 0,
                interruptible: true,
                need_trigger: None,
                eligibility: legal.clone(),
                terms: terms(id),
            });
            kernel.actions.push(AgentActionDef {
                id: id.into(),
                preconditions: legal,
                predicted_effects: outcome,
                cost: 1,
                duration_ticks: 1,
                required_capabilities: Default::default(),
                required_reservations: vec![],
                interruptible: true,
                parameters: vec![],
            });
        }
        kernel.start().unwrap();
        Self {
            kernel,
            who,
            turn: 0,
        }
    }

    fn see(&mut self, subject: &str, predicate: &str, value: impl Into<Value>) {
        self.kernel
            .push_observation(Observation {
                recipient: self.who.into(),
                subject: subject.into(),
                predicate: predicate.into(),
                value: value.into(),
                tick: self.turn,
                source: "game".into(),
                confidence: 1000,
                expiry_tick: None,
                evidence: Value::Null,
            })
            .unwrap();
    }

    fn choose(&mut self) -> String {
        self.turn += 1;
        self.kernel.step(self.turn, 16).unwrap();
        self.kernel.plans[self.who].steps[0].clone()
    }
}
