---
title: "Paint with an agent in the editor"
uid: 01a2c3b3-2a10-7071-956c-3f6100656a6b
alias: e009
state: "proposed"
date: 2026-12-29
lead: "Describe a picture in the editor of Accent CMS, and an agent writes the script that paints it."
related: ["f036", "f037", "f038", "f039", "f040", "f041", "d005", "e007", "e008"]
---

## Overview

An author has an article open and writes into the chat of the editor: "Paint a harbor in the fog for this article, in calm colors." The agent reads the article, writes a short script, checks it, and shows the picture. The author says "less blue, and more boats", and accepts the result.

What is saved is the script, as a code block in the article. So a picture can be changed later, by the agent or by hand. It is small, it is in the history of the site, and it paints the same picture again each time.

The styles of e007 stay the quick way. With them, an author or an agent only chooses a style and its values. A script is for a picture that no style can paint.

## What Accent has today

Read in the code of Accent on 2026-12-29:

| Part | Today |
| --- | --- |
| An agent in the editor | Yes. A chat that knows the open page, and asks before it writes |
| Tools from plugins | Yes. A plugin can add tools that the agent calls |
| A code block that a plugin paints | Yes, see f030 |
| The agent learns that its code block has a mistake | No. No tool of the agent renders a page or a code block |
| The author sees the picture before accepting it | No. The chat shows the change as text |
| The agent sees a picture | No. The messages to the model have only text |

## What a test has shown

The test ran on 2026-12-29 with two languages in the sandbox of a plugin, JavaScript and Rhai. A small and cheap model got a description of eight drawing calls, about half a page, and wrote six scripts in each language. It could not run them.

- **All 12 scripts painted a picture that fits its article**: a storm over the sea, a skyline with wind, a spiral of 365 dots, a bridge, a forest floor, and coffee cups.
- **Two mistakes of the test itself had to be corrected first.** An older part of JavaScript was switched off, and all six scripts used it. The limit for the work of a Rhai script was too low for one of them. The scripts were not changed.
- **In 8 of the 12 pictures, the art ran through the title.** The description had said to keep the title free, and `title()` returned its box. That was not enough, so f037 protects the title without the help of the script.
- **They are quick.** 10 of the 12 pictures took 17 to 34 ms and up to 3 MiB of memory. The two with many wind lines took about 280 ms. The SVG files had 42 to 233 kB.

**What the test has not shown:**

- The chat of Accent. The scripts were written outside of it, without a dialog with an author
- How well an agent changes a script after a wish such as "less blue"
- Models that run on the computer of the author
- Photos below a script
- The real titles. All pictures got the same title, not that of their article, and the model did not know that. It may have made the overlap worse

## The second test

d005 asked for a test with 20 articles and two models. It ran on 2027-01-01, and all 40 scripts paint a picture of their article, one of them after a correction.

The title is the weak part. All titles of the large model are readable, and its art touches three of them. With Inkling 2 Mini, about half of the titles are hard to read, because art or a light area is behind them. In one picture, most of the title cannot be seen. So f037 has to protect the title without the help of the script.

## Order

| Step | What works then |
| --- | --- |
| f036, f037 | A script in a code block, written by hand or by any agent, also outside of Accent |
| f038 | An agent corrects its own mistakes |
| f039 | The whole way in the editor, with the picture in the chat |
| f040, f041 | The agent judges its picture. Good scripts become styles |

The first two steps need no change in Accent. They come after f030.

## Risks

- **Pictures of an agent can look alike.** The guide should show different ways to paint, not only one good example.
- **A script is more than most authors want to read.** They change it with words, not in the code. The history of the site still shows each version.
- **The drawing calls have to stay for years**, because scripts are in articles. Start with few calls, and give the block a version, see f036.
