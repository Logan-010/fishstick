# FishStick

<!--toc:start-->
- [FishStick](#fishstick)
  - [Reports](#reports)
  - [TO-DO](#to-do)
    - [App](#app)
    - [Tools](#tools)
<!--toc:end-->

A speedy agent harness for research.

## Reports

Use `--out` / `-o` to choose where the agent's `report` tool saves Markdown reports:

```sh
fishstick --question "Research my topic" --out ./out
```

The output directory defaults to `out` and can also be set with
`FISHSTICK_REPORTS_PATH`. Reports have unique `.md` filenames, a summary and linked
table of contents at the top, and source footnotes for every finding and summary
point. The agent confirms the actual generated path after saving successfully.

The system prompt guides gradual requirements gathering and reserves `report`
for finalization, not interim updates. The CLI conversation loop remains a TODO.

## TO-DO

### App

- [x] CLI arguments
- [x] Agent integration
- [ ] Event loop
- [ ] TUI

### Tools

- [x] Search
- [x] HTTP(s) requests
- [x] PDF viewer
- [x] Image viewer
- [x] Report generator
