# Finding things by meaning

Use SIGIL for a question such as “Which placements support net repair?” Keep three answers distinct. The catalog identifies possible objects. An observer receives only permitted evidence. The world decides whether an attempted action can happen now.

## From catalog matches to a scene

Use the [placement skill](../skills/blackaxiom-placement/SKILL.md) to check a candidate in the host.
The [worked examples](../skills/blackaxiom-placement/references/placement-design.md) cover a kit whose lid
hits a shutter and a drying rack that narrows the cart route. The same checks apply to hand-placed and generated objects.

For the contracts see [NEXUS §25](../specs/nexus/SPECIFICATION.md), [SIGIL SG01–03](../specs/sigil/SPECIFICATION.md)
and [ANIMUS §8](../specs/animus/SPECIFICATION.md).

## Pick an example

Each row has an editable catalog. The [host code](../examples/sigil/src/contrasts.rs) runs both sides of each change. The [quay host](../examples/sigil/src/host.rs) also records and replays the result.

| Example | What the catalog knows | Change one input | Expected result |
|---|---|---|---|
| [Coastal workshop](../examples/sigil/fixtures/coast.json) | A model, sound, composition and three placements share a purpose | Close the quay | Port placements remain discoverable. Work there is refused. |
| [A sound behind a wall](../examples/sigil/fixtures/watch.json) | A bell and klaxon can both ring | Open the shutter | Both sounds remain plausible. The east lamp becomes visible. A sign carrying the same mark is excluded by type. |
| [Board game](../examples/sigil/fixtures/draft.json) | The bridge and mill are river tiles with a wheel | Take the bridge | The mill is the last legal tile. A scoring card and the ford never qualify. |
| [Restricted archive](../examples/sigil/fixtures/archive.json) | A sealed letter has a curator-only connection to an appeal | Switch to the visitor view | The letter remains in the inventory. Its private connection vanishes in both lookup directions. |
| [Political party](../examples/sigil/fixtures/politics.json) | A party and its campaign material concern reform | Withhold the party's pledge | The issue remains associated with the party. The host counts no vote. |
| [Factory](../examples/sigil/fixtures/factory.json) | The mill and a manual reference the imported steel resource. A crane supports the service action. | Take the crane offline | The mill still needs service. The host cannot schedule it. |

The examples use small host inputs to show where decisions live. A real game supplies perception, live board state, voting and equipment availability. Keep the catalog unchanged for those changes. For new content, change a fixture and update its exact expected answers.

## Run the examples

Use a fresh workspace with the SDK's `main` branch. Its manifest pins NEXUS with the discovery contract and SCRIBE with catalog authoring. An older release-authoring checkout uses different pins. Run these commands from the directory containing the SDK.

```powershell
git clone --branch main https://github.com/barnstorm/blackaxiom-sdk
./blackaxiom-sdk/installation/get-repositories.ps1
cargo run --locked --manifest-path blackaxiom-sdk/examples/sigil/nexus-only/Cargo.toml
cargo test --locked --manifest-path blackaxiom-sdk/examples/sigil/nexus-only/Cargo.toml
```

If the SDK is already checked out on this branch, skip the clone. The public NEXUS dependency suffices for the independent reader. To compare it with SIGIL, clone that repository too.

```powershell
./blackaxiom-sdk/installation/get-repositories.ps1 -Sigil
cargo run --locked --manifest-path blackaxiom-sdk/examples/sigil/Cargo.toml
cargo test --locked --manifest-path blackaxiom-sdk/examples/sigil/Cargo.toml
```

On Linux use `sh blackaxiom-sdk/installation/get-repositories.sh` and add `--sigil` for the comparison. The Cargo commands are the same.

## Author an observation catalog

Use the pinned SCRIBE executable on PATH. Begin in a new directory. Only the first command creates the project.

```text
scribe new lookout --template blank
scribe sigil mark lookout watch:ring
scribe sigil register lookout watch sound bell --scope watch:inventory
scribe sigil register lookout watch sound klaxon --scope watch:inventory
scribe sigil attach lookout watch sound bell mark watch:ring --scope watch:labels
scribe sigil attach lookout watch sound klaxon mark watch:ring --scope watch:labels
scribe sigil labels lookout watch sound bell
scribe sigil find lookout mark watch:ring
scribe sigil validate lookout
scribe sigil export lookout
scribe sigil read lookout/dist/world.sigil.json
```

Expect the bell to carry one mark, and the mark to return two sounds. Remove the klaxon's association using `scribe sigil detach lookout watch sound klaxon mark watch:ring --scope watch:labels`. Repeat the find. Only the bell should remain. Repeat the export before distributing the updated file.

A muffled ring can leave the source unknown even when the editor knows where every sound is stored. Only give the observer its permitted evidence. Public exports exclude private contributions and registrations. Mark names and definitions remain public. Use an independently trusted catalog pin for restoration. See the [replay and replacement checks](../examples/sigil/README.md).
