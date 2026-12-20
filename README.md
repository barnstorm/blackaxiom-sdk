# BlackAxiom SDK

Turn one consequence of a game or story idea into a runnable test. Declare a world once, give each actor its own evidence and priorities, and test what changes when one of those inputs changes. An actor might be a porter, a player, a business or an institution. Your game can keep its world, decision code and movement.

## Start with a working project

This branch is the **release-authoring candidate** after v0.1.0. Use Git and stable Rust in a new directory. The SDK clone requires repository access. The seven pinned dependencies are public. If you already cloned this branch, skip the first command.

~~~powershell
git clone --branch release-authoring https://github.com/barnstorm/blackaxiom-sdk
./blackaxiom-sdk/installation/get-repositories.ps1
cargo run --locked --manifest-path blackaxiom-scribe/Cargo.toml --bin scribe -- run blackaxiom-sdk/templates/project-full
~~~

Expect `PASS run:relit` and four passing assertions. See [installation](installation/README.md) for the shell installer and [quickstart](QUICKSTART.md) for the Windows kit, source archive and host.

## Give an agent your idea

Paste this with a short description of your game.

> Read blackaxiom-sdk/SKILL.md. My idea is [idea]. Keep [systems my game already supplies].
> Use the worksheet to identify who knows what, who chooses and who can refuse. Build one observable consequence in a new folder.
> Predict and test the result of changing one input. Test missing evidence or a refusal when relevant.
> Make one expectation deliberately wrong in a disposable copy, show the named failure, then validate, run and export the correct project.
> Tell me which field I can change, what difference to expect and what the game still has to implement.

Use the [skill](SKILL.md), [worksheet](templates/decomposition.md) and [schema lookup](tools/README.md). A passing starter project verifies setup. Your own assertions verify the idea.

| Question | Working reference |
|---|---|
| What does a listener learn behind cover? | [Sensing and uncertainty](examples/senses/README.md) |
| How can two actors choose different approaches to the same place? | [Navigation samples](examples/shelter/README.md) |
| How can a seat change its play after a loss? | [Adaptive play](examples/draft/README.md) and [a game-owned board](examples/decisions/README.md) |
| What survives a change of representative? | [Private memory and inherited obligations](examples/ferry/README.md) |
| Which depot gets a scarce shipment? | [Logistics and a standalone Rust host](examples/logistics/README.md) |

[Component boundaries](guides/system-boundaries.md) · [Integration](guides/host-integration.md) · [Verified revisions and open work](RELEASE-MANIFEST.json)
