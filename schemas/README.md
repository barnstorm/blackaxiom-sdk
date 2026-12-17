# Schemas: the names that exist

Generated from the code by `sdk generate`. If a section, key, operator, command or `core:` name
is not here, do not use it. **Search these files; do not
read them whole** (`forms.json` is large).

| File | Ask it |
|---|---|
| `project-sections.json` | Which sections does `project.json` have, who reads each, and which keys does an entry take? Also the keys of every part of a graph (`graph_parts`). |
| `narrative-language.json` | Every narrative condition operator and effect type, with the keys it takes. |
| `project.schema.json` | The same as a JSON Schema. An editor completes and checks keys with it. |
| `forms.json` | What does this field mean, which type and options does it have? `kinds` by section, `actor_fields`, and `society.commands`: every society command with its parameters. |
| `edict-catalog.json` | World commands and their parameters, the events the world emits and their payloads, the expression operators, the profiles. |
| `world-records.json` | The fields of each kind of record (`records`), for `record`, `count`, `first` and the `records` query. Every event with its payload (`events`), the society's included. |
| `vocabulary.json` | Every name each engine already defines, by kind. Many have no `core:`: ANIMUS owns the predicates `open`, `at`, `available`, `location` and others. Do not give one of them a second meaning. |

```powershell
Select-String -Path schemas/forms.json -Pattern '"core:create_channel"' -Context 0,40
```

```text
rg -A 40 '"core:create_channel"' schemas/forms.json
```

They hold names, not meanings. `scribe validate` decides whether a project is valid, with the engines' own loaders.

## Forms that are easy to get wrong

**World expressions** (`world_actions`, `rules`, `checks`): a plain value is itself.

| To read | Write |
|---|---|
| an input of the action, or a field of the trigger's payload | `{"event_field": "target"}` |
| an attribute | `{"attr": {"entity": {"event_field": "target"}, "key": "short"}}` |
| a balance | `{"balance": {"account": "account:bay:dock", "resource": "wh:crate"}}` |
| the account of an entity you were given | `{"op": "concat", "args": ["account:", {"event_field": "target"}]}` |
| a field of a record | `{"record": {"collection": "offices", "id": "office:reeve", "field": "holder"}}`. **The field is not always the command's parameter:** a person is created with `place` and kept with `place_id`. A wrong field reads as unknown, without an error. |
| how many records match, or the first | `{"count": {"collection": "memberships", "where": {"individual": x, "active": true}, "limit": 50}}`, and `first` likewise. Past `limit` it fails. |
| one person's trust in another | `{"dimension": {"from": x, "to": y, "name": "trust"}}` |
| what someone believes of a fact record | `{"belief": {"holder": x, "fact": y}}`: a confidence, or unknown |
| an attribute with active rule instances applied | `{"derived": {"entity": x, "field": "attack"}}` |
| a seeded random number below 10 | `{"rand": {"stream": "weather", "bound": 10}}` |
| a map, as a payload or attributes | `{"map": {"target": {"event_field": "target"}}}` |
| a comparison | `{"op": "lt", "args": [a, b]}`. Two arguments: nest `add` for three. |

The collections that `record`, `count` and `first` may read are `record_collections` in `forms.json`. The event that a
rule or action belongs to also has `$type`, `$tick`, `$actor_id` and `$subjects` as event fields.

**Types.** An entity type's attribute: `bool`, `int` or `string`. A predicate also `entity`, `fixed`, `symbol`, `list`,
`map` or `any`. There are no floating-point numbers. Hold money in cents, and say so in the unit.

**Narrative conditions** are a different, smaller language: `{"op": "all", "args": [...]}`, `{"op": "not", "arg": ...}`,
`{"op": "event_occurred", "event_type": "..."}`. `narrative-language.json` has them all. They cannot do arithmetic. If a development needs a sum, let a world rule
turn it into a fact or an event.

**Beliefs** are `"subject.predicate": value`.
