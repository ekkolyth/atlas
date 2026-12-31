# Copywriting

Headings, taglines, subtitles, descriptions, labels, list items, and button text.

## Punctuation

- Headings may end with a period or not. Be consistent within a page.
- End full sentences and paragraphs with a period.
- End standalone descriptive text with a period: taglines, subtitles, tier descriptions like "For professionals and growing teams.", and single-line descriptions.
- Leave the period off list items, such as feature bullets in a pricing card.
- Never use emojis in headings, descriptions, buttons, labels, or any other text.

## Interface copy

Read the whole flow before changing one string: the screen before, the control, and the message that follows it.

- A label says what will happen when the control is used, not the gesture that triggers it: "Export invoices", not "Click here".
- When the outcome is not obvious from context, use a verb plus its object: "Archive project". On a mobile sheet or modal the action button is a bare verb ("Archive"), because the sheet's title already names the object. `react/mobile/component-style.md` owns that rule and wins.
- A confirmation names the action in the message and on the button: "Delete 3 drafts?" with "Delete drafts" and "Keep drafts". Never "Yes", "No", or "OK".
- For a destructive action, name the object and what is lost. When the action can be reversed safely, offer undo and skip the confirmation.
- Use one term per concept across the product. If the list says "workspace", the settings, the emails, and the errors say "workspace".
- An error says what failed, why when the system knows, and how to recover: "The file is over 20 MB. Upload a smaller file, or split it in two." Never state a cause or promise a fix the system cannot know; say the cause is unknown and give the next step.
- Don't show an internal code as the main message, and don't joke in an error about payment, deletion, privacy, or lost access.
- Validation text names the field and what to enter, without blaming the user: "Enter a date after 1 March."
- Loading text names the real operation: "Importing 240 contacts", not "Loading". Show progress only when the system reports it.
- An empty state says which kind of empty it is (first use, no results, a filter that hides everything, no permission, or a failed load) and gives the next action. See [States](states.md).
- Keep success brief: say what was completed. Add what happens next only when it changes what the user does.
- Helper text answers a question the control raises ("Shown on your public profile"). If it only repeats the label, delete it.
- A heading and the line under it never say the same thing. If the heading already explains the state, the line adds a new fact or goes.
- Write whole messages that can be translated as one unit. Never build a sentence by joining fragments around a variable, and leave room for text that grows in translation.
- Link text makes sense read alone, and an icon-only control has an accessible name that matches what it does.

## Honesty

- Never invent a claim, price, customer, quote, rating, award, timing, command, feature, or proof. Urgency and scarcity count too: no "only 3 left" unless the stock figure is real.
- When a fact is missing, ask the user or use a labeled placeholder from [Placeholder content](placeholder-content.md). Never fill the gap with a plausible value.
- Label sample data and scripted demos as examples, once, where they first appear.
- Check every date, count, and total against its source. A summary must agree with the rows it summarizes.
- Check each stated cause ("because", "so", "as") against the source. If the source doesn't give the cause, cut it.
- Ask before changing a factual claim, legal wording, or a term that may be specific to the user's field.
- Keep a legal, medical, or financial caveat even when it makes the sentence longer.

## Marketing copy

- Open [Copy tells](copy-tells.md) for any marketing text you write.
- Open [Copy method](copy-method.md), [Copy voices](copy-voices.md), and [Copy moves](copy-moves.md) when you write a marketing page's copy from scratch.
