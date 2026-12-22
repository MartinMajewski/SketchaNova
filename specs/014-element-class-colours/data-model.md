# Data model — Interface state

No new persistent entity is necessary.
The [interface contract](contracts/interface.md) defines the visible result.

| Input | Derived value | Lifetime |
| --- | --- | --- |
| Existing group, layer or geometry icon role | Default class tint | Row paint |
| Layer refusal, source, active layer or hidden geometry | Explicit state tint | Row paint |
| Existing layer and element selections | Selected label rectangle | Current frame |
| Active project index and tab frame | Lower line and inward glow | Current frame |
| Existing ribbon category and mode | Optional mark and measured width | Ribbon layout |
| Existing command availability, lock, tool and hover | Button appearance | Button paint |
| Static font bytes and proportional fallback list | Named Oxanium family | egui context |

## Transitions and invariants

- A rename changes only the label. The class follows the role.
- A state tint overrides the class tint. When the state ends, derive the class tint again.
- A selected label retains its fill when a different row gets the reference highlight.
- If the user selects several elements, decorate each visible selected label independently.
- If a group collapses, its hidden children produce no glow. Do not transfer their selection to the group.
- If a tab closes or the user changes projects, derive the active line from the new active index.
- If the window has no project tab, draw no tab line.
- A category mark follows its category through each width change. It has no separate action.
- An unavailable tool retains its existing appearance and behaviour. For an available tool, active takes priority over hover.
- A font fallback changes only the glyph. Preserve the original project name and the unsaved indicator.

Do not store rectangles, duplicate selection sets or start a timer.
No migration, serialisation change or new command is necessary.
