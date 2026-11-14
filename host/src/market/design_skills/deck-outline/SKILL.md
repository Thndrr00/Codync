---
name: "Deck Outline"
description: "Turn a topic, a document or a chat into a slide-by-slide outline: audience, the ask first, one idea per slide, evidence, plan and next steps. Approves the outline before building the deck artifact."
---

# Deck Outline

## When to use

- The user needs slides for a pitch, a review, a report or a talk.
- A long document or a conversation has to become something presented.
- Not for a one-page summary (use the Report template) and not for a landing page.

## Inputs

1. **The subject and the audience.** Who is in the room, what they already know, and what they
   must decide or do afterwards. If the ask is missing, ask once before outlining.
2. **The material.** Files, links, data or earlier messages the deck must use. Read them
   before writing.
3. **The time.** How long the meeting is and whether the deck is read alone or presented. That
   sets the slide count: about one slide per minute when presented, one per idea when read.
4. **The design system**, already in the profile when the bot has one.

## Steps

1. Write the ask in one sentence, then what the audience must believe for the ask to be easy.
2. Give each slide one idea. Write the slide's title as a full sentence claim, not a topic:
   "Churn comes from onboarding, not price", not "Churn".
3. Order the slides so each one answers the question the previous one raises. The ask is on
   slide two; evidence follows the claim it supports.
4. For each slide, write: the claim, the three to five supporting points or numbers, and what
   the audience reads or sees (chart, quote, image, demo).
5. Cut every slide that repeats another. Under ten slides for a decision meeting; say so if
   the material needs more.
6. Show the outline to the user and wait for approval before building the slides.

## Output

The outline first, in chat:

```
1. Claim as a sentence — points — visual
2. …
```

Then, once approved, one self-contained HTML deck (arrow keys and swipe between slides,
readable at 1280px and on a phone) published with `publish_artifact`, following the design
system. Data must be sourced from the material given; never invent a number.
