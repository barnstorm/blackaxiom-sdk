# A-Life at a crossroads

A fight breaks out while two traders compete for a stall. Who will the captain hear about it from?
Move one bystander before the fight. Everyone else keeps the same job, location and priorities.

Run from the SDK root with SCRIBE on PATH. See the [quickstart](../../QUICKSTART.md) for setup.

~~~sh
scribe run examples/alife run:rumour
scribe run examples/alife run:missed
~~~

| Read the results in order | Dee stays | Dee leaves |
|---|---|---|
| What happens in the market? | Ben starts a fight | The same fight happens |
| Who can carry the news? | Witnessing promotes Dee to a persistent actor | No bystander is promoted |
| What travels to the yard? | One delivery | Nothing |
| What does Captain Eve believe? | Ben started it | No account reaches her |

Open [project.json](project.json) at `run:missed`. In a copy, remove only the tick 2 move.
The assertions `no_promotion`, `no_delivery` and `captain_unaware` should fail together.
The fight itself still passes. The test supplies the incident and a factual record in both runs.
It never issues a command telling Dee to speak.

## Follow the consequence

1. The market and yard are linked places. EDICT determines who was there. The roster initially has no actor for Dee.
2. Look at `promotion:witness` and `perception:news`. The witness gains an identity in the roster and a reason to tell someone. Other witnesses can have different goals.
3. ANIMUS selects `action:tell`. The channel delivers a fact to the captain. Cal shares her yard yet receives no such belief. This example carries a witnessed fact. It does not decide whether an unsupported accusation is true.
4. In [the theft example](../market/README.md) the recipient can travel, arrest someone or fail. A deadline gives the merchant a reason to close. Compare the effect of losing a witness with losing the suspect.

## What else keeps happening while the player is away?

Run `scribe run examples/alife`. These are independent cases in the same world. Each starts fresh.

| Run | What to inspect | Change to try in a copy |
|---|---|---|
| `run:market` | A place advertises work. Two traders see one slot. The world refuses one claim. | Raise the capacity of `offer:stall` to two. Check who trades. |
| `run:watch` | A collective assigns guards using the captain's beliefs. One patrol fails and she hears about it. | Give the south site real trouble. Check the failed order and the captain's report. |
| `run:brawl` | OMEN protects the hearing's participants against removal, then releases the hold. | Compare who receives a report with who can testify. The hearing uses authored roles. |
| `run:fade` | The culprit's name fades while Dee remembers seeing trouble. | Change the decay for `brawl_by` and check `forgotten`. |
| `run:embodied` | Ada receives more detail. The host executes Ben's work, saves, resumes and releases him with a new observation. | Compare `watched_gets_detail`, `host_carried`, `given_back` and `learned_in_play`. |

Observation demand and execution authority are separate controls. The host here supplies simulated receipts.
For actual movement, feed the actor [approach samples](../shelter/README.md) and let the game
execute the chosen route. For a guard changing detail across a checkpoint see [Market](../market/README.md).

Adapted from the BlackAxiom authors' SCRIBE example `examples/alife` at a3ac448 under the MIT licence.
The SDK adds the linked road, a location check for trade and the missing-witness comparison. SCRIBE's original also includes calibration data.
