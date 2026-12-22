# What does the suite require?

Start with a change somebody could observe. Follow its identity through the applicable contracts.
Use the sections below to find the right text, then read the actual clause, its scope and exceptions.
A reference implementation, an optional provider and a mandatory result can have different requirements.

| Question | Where to start | Where the result goes next |
|---|---|---|
| Who can commit a change? What survives refusal? | [EDICT](edict/SPECIFICATION.md) §§10, 12, 15–16 and [addendum](edict/edict_addendum_01.md) E3–E7 | [NEXUS](nexus/SPECIFICATION.md) §§7, 9–11 for ownership, receipts, events and timing |
| Who may see a result? Who learns from it? | EDICT §§13, 20 and E8, then NEXUS §§7, 10 | [ANIMUS](animus/SPECIFICATION.md) §§6–9 and [addendum](animus/animus_addendum_01.md) A3, A8 for evidence, adaptation and persistent records |
| Does a concern survive a different decision? | [OMEN](omen/SPECIFICATION.md) §§7–12, 16–19 for instances, roles, occurrences and obligations | NEXUS §14, EDICT §15 and ANIMUS §§9–11 for intervention, authorization and choice. OMEN §§20–23 cover integration and history. |
| Can an actor continue, delegate or change how it acts? | ANIMUS §§9–13 and A4–A7, A9 | NEXUS §13 for execution and [ORACLE](oracle/SPECIFICATION.md) §§8–11, 20–23 if replacing the chooser |
| Can I find an associated record and then use it? | NEXUS §§15, 25 and [SIGIL](sigil/SPECIFICATION.md) | The host resolves references. Check observer and authority contracts before use. |
| Can content express this and can I prove it after restore? | [SCRIBE](scribe/SPECIFICATION.md) §§11–12, 14, 16–23 | NEXUS §§18–19 and each participating provider's persistence contract |

## How to weigh evidence

* [Architecture and owner decisions](nexus/ARCHITECTURE.md) summarize the design. Specifications govern where they disagree. Check the [manifest](../RELEASE-MANIFEST.json) for the pinned revisions and explicit deferrals.
* Read EDICT and ANIMUS with their engineering addenda linked above. Both carry the status “Proposed implementation requirements”. Identify the source of each requirement. The [OMEN addendum](omen/omen_addendum_01.md) explicitly awaits approval and defers to the base specification. Keep proposed extensions separate.
* [ANIMUS field dispositions](animus/ADDENDUM-FIELD-DISPOSITIONS.md) report implementation status at the time of that inventory. Check for later behavior before claiming a field is still inert. [SCRIBE authoring guidance](scribe/AUTHORING_GUIDANCE.md) includes a supersession note.
* Report a clause, the provider/profile it applies to, the smallest run that exercises it and what you observed. State which layer you could not test. An installed SDK can prove a working route or a reproducible discrepancy. Proving that no implementation exists may still require the pinned source.

Each package directory contains its original LICENSE. The SDK generator reads the named documents at the manifest commits with LF line endings. Only SIGIL's documentation and license are included from that optional private repository. Without that checkout the SDK retains the bundled copy. The host uses the integration contracts above. Its source and the private Godot binding are separate.
