---
name: "Deck Export"
description: "Turn an approved artifact or deck into a PowerPoint file (.pptx) and send it to the user. Use when the user asks for the slides as a PowerPoint, PPTX or file for a meeting, not for making the deck itself."
---

# Deck Export

The artifact is the source of truth. This skill only converts what the user already approved
(`docs/features/artifacts.md`): same slides, same titles, same numbers. Never add, drop or
reword a slide to make the export easier.

## When to use

- The user asks for a `.pptx`, PowerPoint, slides file or "the deck in PowerPoint".
- A deck artifact was approved and someone needs it in a meeting tool.
- Not for making the deck: outline it with the Deck Outline skill and publish the deck artifact first.

## Inputs

1. The artifact id, from its card or `list_artifacts`. If several match, ask which one.
2. Its manifest: a deck's slide titles and speaker notes (the `slides` you published). For a page
   artifact, its `<h2>`/`<section>` headings become slides.
3. Its HTML path, from `list_artifacts` (`path`), when the slide text has to be read again.

## Steps

1. Read the artifact with `list_artifacts` and confirm its `kind` and title. Use the slides the
   user approved; if it is a page, split it at its top-level headings, one per slide.
2. Write a PowerPoint with `python-pptx` (a documented, headless library; nothing else is
   installed for this). Check it once:
   `python3 -c "import pptx; print(pptx.__version__)"`.
3. If `python-pptx` is missing, do not install anything silently. Tell the user the one command
   that adds it on their computer (`python3 -m pip install --user python-pptx`, or
   `py -m pip install --user python-pptx` on Windows) and offer a PDF from the artifact viewer,
   or the HTML deck, meanwhile.
4. Write the deck to the bot's working directory as `<title>.pptx` with a script like this,
   filled from the approved slides (titles and bullets from the slide, notes from its notes):

   ```python
   from pptx import Presentation
   from pptx.util import Inches, Pt

   slides = [{"title": "...", "bullets": ["..."], "notes": "..."}]  # the approved deck
   deck = Presentation()
   deck.slide_width, deck.slide_height = Inches(13.333), Inches(7.5)
   for item in slides:
       slide = deck.slides.add_slide(deck.slide_layouts[1])  # title and content
       slide.shapes.title.text = item["title"]
       body = slide.placeholders[1].text_frame
       body.clear()
       for index, bullet in enumerate(item.get("bullets") or []):
           paragraph = body.paragraphs[0] if index == 0 else body.add_paragraph()
           paragraph.text = bullet
           paragraph.font.size = Pt(20)
       if item.get("notes"):
           slide.notes_slide.notes_text_frame.text = item["notes"]
   deck.save("<title>.pptx")
   ```

5. Check the file exists and has one slide per approved slide (`python3 -c` with
   `len(Presentation(...).slides)`), then share it with `send_file("<title>.pptx", name:
   "<title>.pptx")` in your own chat. In a group, say where the file is written instead: file
   sharing is for your own chat.
6. Tell the user in one line what you sent: the title, the slide count and the file name. Do not
   publish a second artifact for the file.

## Limits

- PowerPoint export needs `python-pptx` on the computer that runs you. Without it, stop at step 3;
  never claim a file that was not created.
- Keep the user's design: the deck's titles and order come from the artifact. Fonts fall back to
  the default theme; say so only if the layout visibly changes.
- Images embedded as data URLs in the artifact are not copied by the snippet above. For a slide
  with an image, save it from the HTML's data URL and add it with `slide.shapes.add_picture`,
  or leave the image out and say so.
