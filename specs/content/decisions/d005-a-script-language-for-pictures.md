---
title: "A script language for pictures"
uid: 01a2c3b3-2a3f-754d-a189-81037eeae157
alias: 'd005'
state: "accepted"
date: 2026-12-29
lead: "Rhai inside of the plugin, with drawing calls of our own."
epic: "e009"
related: ["e009", "f036", "f037", "d004"]
---

<!-- MADR 4: https://github.com/adr/madr/releases/tag/4.0.0
     The `state` field carries the MADR `status`. -->

## Context and Problem Statement

An agent in the editor of Accent CMS should paint a picture from a description. A painting of accent-paintr is Rust code that has to be compiled, which an editor cannot do. In which form does the agent write a picture?

## Decision Drivers

- Models of all sizes have to write it without mistakes, also small ones that run on the computer of the author
- The text comes from a model that has read pages of other people, so it is not trusted
- The same text has to paint the same picture on each computer, also in some years
- An author can read it, and change a color or a number
- The engine has to be maintained and has to run in a plugin

## Considered Options

1. The agent only chooses a style and its values
2. The agent writes SVG
3. A list of shapes as YAML or JSON
4. A script in Rhai
5. A script in JavaScript, with Boa
6. An image model paints the picture

## Decision Outcome

Chosen option: "A script in Rhai", next to the styles of option 1, which stay the first choice for simple wishes.

Both script languages passed the test in e009. Rhai is chosen because its limits fit better:

| | Rhai 1.28 | JavaScript with Boa 0.22 |
| --- | --- | --- |
| Scripts of a small model that paint a picture | 6 of 6 | 6 of 6 |
| Added to the plugin | 2.1 MB | 6.0 MB |
| Added to the download, compressed | 0.5 MB | 1.6 MB |
| 1500 lines with 40 points each | 160 ms, 4 MiB | 140 ms, 6 MiB |
| Mistake in the text | Line and position | Line and position |
| Loop without an end | Stops with line and position | Stops without a line |
| Loops inside of functions that add up | Stops with line and position | Runs until Accent stops the plugin |
| Known to people | Hardly | Very well |

Rhai counts all operations of a script. So a script that is too much work stops at the same place on each computer. Boa has a limit for loops, but the test got around it with a loop in a function that another loop calls. Then only the time limit of Accent helps, which gives no line, and depends on the speed of the computer.

The language is only a small part of the work. The drawing calls, the limits, the messages and the guide are ours, and they are the same for each language. If Rhai is a problem later, a second language can use them too.

### Why the earlier research of Accent does not decide this

Research papers of Accent look at related questions. R020 and R077 ask in which language people write plugins:

- **R020** rejects Roto because a script can use all memory or run forever. Here the engine runs inside of a plugin, so the limits of the plugin for memory and time are around it.
- **R077** advises against Rhai because hardly anybody knows it. Here an agent writes most of the scripts.
- **R103** says that a model should not calculate places in a diagram. f037 follows that for the title. For art, the test shows that models can do it.
- **R118** proposes to own the rules around a language and to borrow the part that calculates. This decision has the same form.

### Consequences

- Good, because an agent can paint more than any set of styles has
- Good, because a script cannot reach files, the network or other pages
- Good, because it works in a static site, and also without an agent
- Bad, because hardly any author knows Rhai
- Bad, because the drawing calls have to stay the same for years

### Confirmation

Before f036 is built, repeat the test of e009 with 20 articles, one large model and one that runs on the computer of the author. At least 18 of 20 scripts have to paint a picture after one correction. If Rhai misses that and JavaScript does not, take JavaScript.

The test ran on 2027-01-01, and both models passed:

| | Large model | Inkling 2 Mini, on a desktop computer |
| --- | --- | --- |
| Scripts that paint a picture at the first try | 20 of 20 | 19 of 20 |
| After one correction | 20 of 20 | 20 of 20 |
| Time of a script in the sandbox | 7 to 47 ms | 1 to 17 ms |
| Size of the SVG | 35 to 272 kB | 12 to 42 kB |
| Time to write a script | About 25 s | 2.8 to 8 min, two at the same time |

- The only mistake was `a ? b : c`, which Rhai does not have. The message with its line was enough for the correction.
- Each article had its own title, and two were in German. The models had the same description of the calls as in the first test, and could not run their scripts.
- Inkling 2 Mini has 26 billion parameters and needs 24 GB of memory. Smaller models, for usual laptops, are not tested.
- The test has one run for each article, and no comparison with JavaScript.

## Pros and Cons of the Options

### The agent only chooses a style and its values

- Good, because the result is always designed, and a mistake is nearly impossible
- Bad, because a harbor in the fog is not among the styles

### The agent writes SVG

- Good, because models know SVG, and it needs no engine
- Bad, because a picture with 1500 lines is too long to write
- Bad, because the model does not know how wide a title is
- Bad, because a seed or a small change needs a new picture

### A list of shapes as YAML or JSON

- Good, because it is easy to check
- Bad, because repetition, chance and noise need loops and formulas. Such a list turns into a language of its own

### A script in Rhai

- Good, because of its limits, its size, and because it is written in Rust only
- Good, because it has no access to anything that we do not add
- Bad, because models have seen little of it. In the test, a few lines about its differences were enough

### A script in JavaScript, with Boa

- Good, because everybody knows it
- Bad, because of the limits above and the size
- Bad, because more has to be switched off: the clock, `eval` and the random numbers

### An image model paints the picture

- Good, because it can paint anything, also like a photo
- Bad, because it needs a service that costs money for each picture, or a strong computer
- Bad, because the same words give another picture each time, and text in it is often wrong
- It is no contradiction. Such a picture can be uploaded like a photo, and f031 puts the title over it

## More Information

Not tested: QuickJS and Lua, which are written in C, and Starlark. Roto needs a compiler for machine code, which does not work inside of a plugin.
