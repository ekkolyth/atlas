# Critique rubric

Reference for the judging step of [`ux-critique`](../SKILL.md): the cognitive load checklist, the ten usability heuristics with their scores, and the kinds of user to walk through the primary action. The names here are for working notes. The report describes each problem as the user meets it.

## Cognitive load

Cognitive load is the mental effort a screen asks of the user. Part of it comes from the task and can only be organised: split it into steps, supply defaults and examples, and put related decisions together. The rest comes from the design, such as unclear labels, clutter, extra steps, and patterns that change from place to place. That part should be removed.

### Checklist

Answer each question for the target. Every "no" is a finding.

- **One focus.** Can the user finish the primary action without other elements competing for attention?
- **Small groups.** Is information presented in groups of four items or fewer?
- **Related things together.** Are related items grouped by spacing, a border, or a shared background?
- **Clear order of importance.** Is the most important thing on the screen obvious at a glance?
- **One decision at a time.** Can the user settle one decision before the next one appears?
- **Few choices.** Does every decision point show four options or fewer? Top-level navigation may show five.
- **Nothing to carry over.** Can the user act on this screen without remembering something from an earlier one?
- **Detail on demand.** Does complexity stay hidden until the user needs it?

Count the "no" answers: 0 or 1 is low load, 2 or 3 is moderate, 4 or more is high. When load is high, add one finding for the overload as a whole, rated Important or Critical.

### Counting options

People hold about four things in mind at once. At each decision point, count the options, actions, and pieces of information the user has to weigh together.

| Count | What it means |
|---|---|
| 4 or fewer | Fine. |
| 5 to 7 | At the limit. Group them, or hide the less common ones until asked for. |
| 8 or more | Too many. People skip, misclick, or leave. |

What the limit looks like in practice:

- Buttons: one primary, one or two secondary, the rest in a menu.
- Navigation: five top-level items or fewer, the rest under clearly named groups.
- **docs**: four sibling links or fewer visible at each sidebar level, and one reading path through an article, with related links gathered in one block at the end.
- **showcase**: an index asks for one decision, which piece to open, before it offers filter, sort, and tag controls.

### Common failures

| What the user meets | Fix |
|---|---|
| Ten or more choices at once, with none marked as the usual one | Group them, mark the recommended one, and hide rare ones until asked for. |
| Something from an earlier step is needed and no longer visible | Keep it visible, or repeat it where it is needed. |
| No sign of where they are | Show the current location: breadcrumbs, an active navigation item, a step indicator. |
| Technical or domain terms they have to translate | Use plain words. Define an unavoidable term where it appears. |
| Everything has the same visual weight | One primary element, two or three secondary, the rest quieter. |
| Similar actions work differently in different places | Give the same kind of action the same control and the same behavior. |
| Reading, deciding, and navigating are all demanded at once | Put the steps in order so the user does one thing at a time. |
| The information for one decision is spread over screens, tabs, or dialogs | Put what a decision needs beside the decision. |

## Heuristics

Score each heuristic from 0 to 4. A 4 means excellent, not good enough, and most screens earn a 2 or a 3 on most heuristics. Every score below 4 needs a finding that says what is missing.

Mark a heuristic n/a, with a one-line reason, when the target has nothing it could apply to. On **marketing** and **showcase** targets that is often "Is fast for people who come back" and "Offers help where it is needed".

### Shows what is happening

Look at: loading indicators on anything that waits, confirmation after save, submit, and delete, progress through multi-step tasks, the current location in navigation, and validation while the user fills a form.

- **0** — No feedback. The user guesses what happened.
- **1** — Most actions give no visible response.
- **2** — Some states are shown and large gaps remain.
- **3** — Most actions give clear feedback, with small gaps.
- **4** — Every action confirms, and progress is always visible.

### Uses the user's words

Look at: terms the audience already uses, information in the order they expect, icons they recognise, and reading order that follows importance.

- **0** — Technical terms throughout, foreign to the user.
- **1** — Mostly confusing without expert knowledge of the domain.
- **2** — Mixed: some plain language, some unexplained terms.
- **3** — Mostly natural. An occasional term needs context.
- **4** — Reads the way the user would say it, everywhere.

### Lets the user back out

Look at: undo and redo, cancel on forms and dialogs, a clear way back, a way to clear filters, search, and selections, and a way out of a long or multi-step task.

- **0** — The user gets stuck and has to refresh to leave.
- **1** — A way out exists but is hard to find.
- **2** — The main paths have a way out and the edge cases have none.
- **3** — The user can leave or undo most actions.
- **4** — Undo, cancel, back, and Escape work everywhere.

### Stays consistent

Look at: one term per thing, the same action giving the same result everywhere, platform conventions followed, and matching color, type, spacing, and components.

- **0** — Reads like several products joined together.
- **1** — Many similar things look or behave differently.
- **2** — The main paths match and the details differ.
- **3** — An occasional difference, none confusing.
- **4** — One system. Behavior is predictable everywhere.

### Prevents mistakes

Look at: confirmation before delete and overwrite, controls that rule out invalid input such as a date picker or a select, defaults that are usually right, labels that cannot be misread, and autosave or draft recovery.

- **0** — Mistakes are easy to make and nothing stops them.
- **1** — A few inputs are checked and most are not.
- **2** — Common mistakes are caught and edge cases get through.
- **3** — Most ways to go wrong are blocked before they happen.
- **4** — The controls make a mistake nearly impossible.

### Shows options instead of asking the user to remember

Look at: options visible on the screen, help beside the control it explains, recent items and history, autocomplete and suggestions, and text labels on icons.

- **0** — The user has to memorise paths and commands.
- **1** — Many features are hidden, with few visible cues.
- **2** — Main actions are visible and secondary ones are hidden.
- **3** — Most things can be found by looking.
- **4** — Everything can be found by looking. Nothing has to be memorised.

### Is fast for people who come back

Look at: keyboard shortcuts for common actions, recent items and favorites, bulk actions, settings the user can change, and whether those features stay out of a new user's way.

- **0** — One fixed path with no shortcuts.
- **1** — Few alternatives to the main path.
- **2** — Basic keyboard support and limited bulk actions.
- **3** — Keyboard navigation and some customisation.
- **4** — Several paths, bulk and keyboard features, and customisation.

### Shows only what is needed

Look at: only the information each step needs, a hierarchy that directs attention, color and emphasis used for a reason, and no decoration competing with content.

- **0** — Everything competes for attention equally.
- **1** — Cluttered. What matters is hard to find.
- **2** — The main content is clear and the edges are busy.
- **3** — Focused, with small distractions.
- **4** — Every element on the screen has a job.

### Helps the user recover from an error

Look at: error messages in plain words, the exact problem named ("Email is missing @", not "Invalid input"), a next step offered, the message placed beside its cause, and the user's input kept.

- **0** — Codes, technical terms, or no message at all.
- **1** — A vague message with no guidance.
- **2** — Names the problem and not the fix.
- **3** — Names the problem and offers a next step.
- **4** — Points at the exact problem, offers the fix, and keeps the user's work.

### Offers help where it is needed

Look at: help that can be searched, help beside the control it explains, help organised by task, short pages that can be scanned, and help reached without leaving the screen.

- **0** — No help anywhere.
- **1** — Help exists and is hard to find or off the point.
- **2** — A FAQ or docs exist, separate from the screen.
- **3** — Searchable and mostly organised by task.
- **4** — The right help appears at the moment it is needed.

## Kinds of user

Pick two or three kinds from the table. Walk each through the primary action from start to finish, and report the exact element or interaction that stops them.

| Target | Walk through as | They test |
|---|---|---|
| **marketing** page | new to this kind of product, tries the edges, on a phone | first impression, trust, small screens |
| **app**: dashboard, admin, or data-heavy screen | expert in a hurry, keyboard or screen reader | speed, keyboard access |
| **app**: checkout or payment | on a phone, tries the edges, new to this kind of product | small screens, edge cases, clarity |
| **app**: onboarding | new to this kind of product, on a phone | confusion, interruption |
| **app**: long form or multi-step form | new to this kind of product, keyboard or screen reader, on a phone | clarity, access, small screens |
| **docs** | new to this kind of product, expert in a hurry, keyboard or screen reader | finding the page, looking up one fact, reading order |
| **showcase** | on a phone, new to this kind of product, keyboard or screen reader | small screens, finding a piece, access to images |

When the atlas `vision.md` or a product doc in the repo describes the real users, add one kind taken from that description. With no such record, use only the kinds below.

- **An expert in a hurry.** Knows similar products, skips instructions, and reaches for the keyboard and bulk actions. Stopped by: onboarding that cannot be skipped, a primary action with no keyboard path, slow animation that cannot be skipped, one-item-at-a-time work where a batch is natural, and confirmation for a low-risk action.
- **Someone new to this kind of product.** Reads every instruction, hesitates before an unfamiliar control, and takes each label literally. Stopped by: icons with no text label, unexplained terms, no visible help, no clear next step after an action, and no confirmation that an action worked.
- **Someone using a keyboard or a screen reader.** Moves through the screen in order, relies on labels and headings, cannot see hover or color-only signals, and may zoom to 200%. Stopped by: click-only controls, missing focus indicators, meaning carried by color alone, unlabelled fields and buttons, time limits with no extension, and custom components a screen reader cannot follow.
- **Someone who tries the edges.** Enters empty, very long, and unexpected values, goes back, refreshes mid-task, and opens a second tab. Stopped by: an action that looks finished and failed silently, an error that shows technical details or leaves the screen broken, an empty state with no guidance, and work lost on refresh or navigation.
- **Someone on a phone who gets interrupted.** Uses one thumb, may be on a slow connection, leaves and comes back, and avoids typing. Stopped by: a primary action at the top of the screen out of thumb reach, progress lost on switching away, typing where a selection would do, heavy assets on every page, and tap targets that are small or crowded.
