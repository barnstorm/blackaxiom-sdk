# Look up a declaration

For contract clauses start with the [offline index](../specs/README.md).
Search its package folders with a text editor or `rg -n -i "observer" specs`.
For supported authoring fields use Python 3 from the SDK directory.

~~~sh
python tools/lookup.py world_actions core:emit
python tools/lookup.py learning interval_ticks belief
python tools/lookup.py request_world_action outcomes occurrence_count
python tools/lookup.py --together learning request_world_action
python tools/lookup.py --together core:transmit_information obligations
~~~

Use `--together` to find all shipped projects using every requested name. The first example
finds a review and an actor learning from its result. The second finds information passing
between actors in a project with a deadline. Inspect the paths and run the project to see
whether the mechanisms interact. If no project contains all the terms, the command exits 1.
Drop the flag to find each side separately. Combine the parts in a disposable project and
test the handoff with one source of evidence withheld.

The `guides` list points to the first mention in each matching guide section, including host
terms such as `binding_references` that can appear without a SCRIBE declaration. Read the
surrounding section for alternatives and limits. A guide mention alone does not count as a
schema or project match.

Each result gives the schema category, owner or context, and keys or parameter
descriptions. By default `uses` points into up to three shipped projects and includes a small
example when available. Sections show their first entry. These snippets depend on
the surrounding declarations. Follow the file and path for context.
If neither a definition nor a use is found, the command exits 1 with nearby
names. A use alone is not a schema. Check the appropriate catalog and run SCRIBE.
