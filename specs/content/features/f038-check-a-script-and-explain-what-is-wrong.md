---
title: "Check a script and explain what is wrong"
uid: 01a2c3b3-2b09-759d-b604-9c2a088dc10f
alias: f038
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e009"
date: 2026-12-29
lead: "A tool that tells an agent if its picture works, in words."
dependencies: ["f036", "f037"]
acceptance:
  - text: "An agent calls the tool with a script and gets the mistakes with line and position"
    done: false
  - text: "For a script that works, it gets facts about the picture"
    done: false
  - text: "The tool changes nothing, and runs without a question to the author"
    done: false
  - text: "A picture that a page can show also passes the tool, and the other way around"
    done: false
  - text: "The tool works in the chat, on the command line and over MCP"
    done: false
file_refs: []
related: ["f034", "f037"]
---

## Overview

Two tools of the plugin:

- `get_illustration_guide` returns the description of the calls, the styles and some examples
- `validate_illustration` runs a code block and returns what it finds

## Motivation

An agent in Accent does not learn today that its code block has a mistake. The page shows a warning, but the agent has no tool that renders a page. The author would have to copy the message into the chat.

## Scope

In scope:

- The two tools, with the names that Accent asks for
- Facts in words, because the model gets only text

Out of scope:

- The picture itself for the model, see f040

## Design

For a script that works, the answer has facts that an agent can act on:

```json
{
  "ok": true,
  "shapes": 412,
  "work": "4 % of the limit",
  "size": "76 kB",
  "title": { "lines": 3, "contrast": 3.1, "shade_added": true },
  "colors": ["#0b1020", "#4e8098", "#f4efe6"],
  "empty": "the lower right quarter",
  "warnings": ["31 shapes are completely outside of the picture"]
}
```

**The time limit is a problem.** Accent stops a tool of a plugin after 50 ms (`plugins.render_budget_ms`). In the test, most scripts took 17 to 34 ms, but two took about 280 ms. The owner of a site can raise the value, but only for all plugins. Better is a limit of its own for tools, as in f034. That is a small **change in Accent**. Until then, the tool stops early and says that it could not check everything.

**The guide.** Accent has skills, which are texts that its agent loads if they fit the task. A plugin cannot bring one, as far as the code shows. So the tool returns the guide, and the documentation offers a skill to copy.

Accent plans its own tool for all code blocks, `check_diagram`, in its research paper R132. If it comes, it replaces the check for mistakes, but not the facts about the picture.
