# Workbench interaction contract

Designed around the [single-junction workflow](roadmap.md) with a preloaded
DD-001 device. At 1440×900 the laboratory user can see the editable layer
stack, terminal metrics, curve and run history together. At 390×844 the
editor collapses, keeping Run and results accessible. Use a drawn cutaway
of the actual stack, numbered surfaces, a warm solar mark and measured-axis
graphs. The most important task is to change a thickness, run, and compare
against the previous curve without losing the device.

| Action | Feedback and recovery |
| --- | --- |
| Open a file | Native user-initiated picker only. Cancellation keeps the old project. No automatic filesystem access |
| Start | Retain old result, show working state and offer cancellation |
| Empty | Show the next action when no result exists |
| Invalid input | Keep the draft and old result, surface the diagnostic and allow correction |
| Incomplete scan | Display available curve, missing metrics marked unavailable with explanation |
| Success | Show metrics and history, switch plot, compare or download |
| Edit after run | Clearly flag the prior result as stale. Loading from history restores its input |

Inspect keyboard focus, contrast, chart labels, both languages, small-screen
fit, reduced motion and long file names. Desktop and loopback browser builds
share the components. Keep local screenshots in ignored outputs.
