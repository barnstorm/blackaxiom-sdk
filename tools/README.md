# Look up a declaration

For contract clauses start with the [offline index](../specs/README.md).
Search its package folders with a text editor or `rg -n -i "observer" specs`.
For supported authoring fields use Python 3 from the SDK directory.

~~~sh
python tools/lookup.py world_actions core:emit
python tools/lookup.py learning interval_ticks belief
python tools/lookup.py request_world_action outcomes occurrence_count
~~~

Each result gives the schema category, owner or context, and keys or parameter
descriptions. `uses` points into up to three shipped projects and includes a small
example when available. Sections show their first entry. These snippets depend on
the surrounding declarations. Follow the file and path for context.
If neither a definition nor a use is found, the command exits 1 with nearby
names. A use alone is not a schema. Check the appropriate catalog and run SCRIBE.
