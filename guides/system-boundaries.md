# Testing the boundaries between systems

For each proposed feature, identify the record that makes a change real, who can see it, who can choose, and what invalidates an earlier choice. Then change just one of those answers. The following are design questions and verification procedures. They introduce no domain rules.

## 1. What if the decision was reasonable and the action is now illegal?

Two actors can learn the same fact and both choose the last unit. The first commit changes availability before the second intent arrives. Keep the authoritative amount and any reservation with the world provider. Let each actor retain its earlier belief until a permitted observation or receipt changes it. Recheck the precondition at commit. Test for one transfer and the refusal code, then account for the remaining balance. A refusal does not disclose the winner's identity.

If the game owns the world, it must implement that check. Keeping another inventory in agency would make a stale belief look authoritative.

## 2. What if a role passes to someone else?

An operation can name a role and also carry a fallback actor ID. When the role binds, OMEN supplies that entity. Granting execution over the fallback alone does not authorize execution over the new holder. Check the request's argument types at authoring time, then resolve the holder and decision authority at runtime. A valid opportunity can still be declined.

Now delay a result from the former executor until after a save, handoff and load. Confirmed work must survive. The former executor cannot commit new progress under the old epoch. This is a separate check from validating the authored request.

## 3. What if someone forgets before a retry arrives?

Track three independent things. The world records what happened. An actor may have a fading estimate of it. A bounded evidence history prevents a redelivered event from teaching the same lesson twice. Give the evidence to one actor, save just before the next fade, deliver it again, then try fresh evidence. Compare against uninterrupted execution. A concealed event changes neither actor's estimate.

Use `belief_decay.interval_ticks` for the cadence of confidence loss. Changing the interval changes behavior. A reminder can move the next boundary. An expired estimate becomes absent. It does not become a false observation. Reusing the event ID only protects a retry within the remembered window. For irreversible transfers keep the operation identity in the authoritative transaction record.

## 4. What if the actor is an institution?

Separate the institution, its current representative and its counterpart. Change only the representative. An institutional obligation can remain in force while the new representative knows nothing about its cause. Store obligations and execution rights under the identities that own them. Send the holder only the permitted notice. Do not copy the predecessor's private memory.

This is a design constraint. Interval decay does not automatically distill an episode into a group reputation or infer a succession policy.

## 5. What if a provider cannot see what changed?

Compare a provider that promises complete change coverage with one that does not. With complete coverage, a quiet epoch can leave dormant pairs alone. Missing coverage permits no such inference. A history gap is a reason to suspend dependent work and resynchronize. It is never evidence that nothing happened.

A separate cost is reporting every deferred node. Call `session.set_report_deferred(false)?` on a Rust session with OMEN if the caller does not consume that list. The `deferred` field will be absent. An empty list would instead mean no visible deferrals. This does not turn off evaluation, recording of reasons or continuation. Re-enable it for inspection. The default includes the list. A session without a narrative provider returns `MissingCapability`.

## 6. Can a component be removed?

Start with the game's existing provider of truth. Retain its decisions too when a direct function suffices. Add ANIMUS for persistent, observer-specific beliefs, competing goals or plans. Add OMEN for conditional developments that need to outlive individual decisions. Choose ORACLE only when a particular decision algorithm is useful. Keep one vocabulary and one execution owner for each operation.

## Run the systems checks

From the directory containing the repositories, run the relevant commands below. The host's feature combinations exercise distinct integration paths.

~~~sh
cargo test --locked --manifest-path blackaxiom-scribe/Cargo.toml --test broken_projects --test execution_authority
cargo test --locked --manifest-path blackaxiom-animus/Cargo.toml --test learning --test fade_interval
cargo test --locked --manifest-path blackaxiom-host/Cargo.toml --no-default-features --test profiles_no_default
cargo test --locked --manifest-path blackaxiom-host/Cargo.toml --all-features --test save_load --test replay --test claim_and_epoch
cargo test --locked --manifest-path blackaxiom-omen/Cargo.toml --test contract
cargo test --locked --release --manifest-path blackaxiom-host/Cargo.toml --test dormant_relationships -- --ignored --nocapture --test-threads=1
~~~

The first two suites check source diagnostics and memory. The next three check replaceability, authority, restore, replay and observer visibility. The last measures the narrative epoch after the world step. Keep cold setup, quiet, one change and a burst separate. Compare work counts and exact participants alongside timings.
