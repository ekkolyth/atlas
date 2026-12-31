---
name: ux-critique
description: "[atlas] use when judging whether a rendered screen works for its users — hierarchy, cognitive load, states, copy, accessibility"
---

# UX Critique

Judges whether one rendered screen works for the person using it, and reports what to fix. It reads and reports only; fixes go to the `design` skill.

Neighbors: `ui-audit` checks code against the UI library's primitives, and `review` and `pr-review` check a diff. This skill judges the screen the user meets.

## 1. Pin the target

Take one target: a page, a screen, or a flow. If the request could mean several, ask which, once, through the harness question prompt (`list-nesting.md`).

Name its surface kind: **app**, **marketing**, **docs**, or **showcase**, as [the `design` skill defines them](../design/SKILL.md#surface-kinds).

Name the primary action: the one thing the target exists for the user to do.

**Done when** you can state the target, its surface kind, and its primary action in one line.

## 2. Look at the screen

Look at the rendered screen in the best way available, in this order:

1. **Rendered.** When the atlas `tools/dev-stack.md` entry maps `up`, run it, open the target at the URL it prints, and view it at a narrow width and a desktop width, in light and dark where the project has both. Run `down` when you finish.
2. **Screenshots.** With no dev-stack mapped, use the screenshots the user supplied.
3. **Source only.** With neither, read the source alone.

Then read the source in every case: the route, the components it renders, and the handler behind each control. Take behavior from the source, because a screenshot shows only one state. For each control on the primary action, trace what happens when it fails.

**Done when** every part of the target has been seen in the best available way, the handler behind every control on it has been read, and you can say which of the three ways you used.

## 3. Judge

Open [`references/rubric.md`](references/rubric.md) and apply each of these in full:

- **Specific to this product.** Could an unrelated product use this layout, copy, and visual style unchanged? Name what ties the screen to this product, or that nothing does.
- **Hierarchy and information architecture.** Compare what the eye lands on first with the primary action. Check the grouping, order, and labels of navigation and content, and whether the user can tell where they are and where to go next.
- **Cognitive load.** Answer every item on the rubric's checklist, and count the visible options at every decision point against the rubric's limits.
- **Heuristics.** Score each of the rubric's ten heuristics from 0 to 4, or mark it n/a where the rubric allows.
- **Users.** Pick two or three kinds of user from the rubric's table. Walk each through the primary action to its end and record the exact element or interaction that stops them.
- **Design references.** Check the target against each of these:
  - States: [`../design/references/states.md`](../design/references/states.md)
  - Copy: [`../design/references/copywriting.md`](../design/references/copywriting.md) and [`../design/references/copy-tells.md`](../design/references/copy-tells.md)
  - Accessibility: [`../design/references/accessibility.md`](../design/references/accessibility.md)
  - Performance: [`../design/references/performance.md`](../design/references/performance.md)
  - Generic looks: [`../design/references/generic-looks.md`](../design/references/generic-looks.md)
  - Native screens only: [`../design/references/mobile-navigation.md`](../design/references/mobile-navigation.md), and [`../design/references/ios.md`](../design/references/ios.md) or [`../design/references/android.md`](../design/references/android.md) for the platform

Write each defect as its own finding with four parts:

- **Where** — `path/to/file:42`, or the element as it appears on screen.
- **What is wrong** — the problem as the user meets it.
- **Fix** — one concrete change.
- **Severity** — one of the four words `pr-review` uses, defined here for a screen:
  - **Critical** — the user cannot finish the primary action.
  - **Important** — the user finishes with real difficulty or confusion, the kind they would contact support about.
  - **Minor** — an annoyance with a workaround.
  - **Nit** — polish; nothing the user does depends on it.

One defect in several places is one finding that names each place. Also record two or three things that work, each with the reason it works.

**Done when** every checklist item is answered, every heuristic is scored or marked n/a, every heuristic scored below 4 has a finding that says what is missing, each chosen user has been walked to the end of the primary action, every design reference above has been checked, and every defect is a finding with all four parts.

## 4. Report

Report in chat, written for a person, in this shape:

```markdown
## <Screen name>: UX critique

<Only when you did not see it rendered: one line saying whether you judged from screenshots or from source alone.>

### What is working

- **<Strength.>** <Why it works.>

### Fix first (<count>)

**<The problem as the user meets it.>**
<Why it matters, in one or two sentences.>
Fix: <the concrete change.>
Where: <file and line, or the element on screen.>

### Worth fixing (<count>)

<Same shape.>

### Polish (<count>)

- **<The problem.>** <The fix, and where.>
```

- Critical and Important findings go under Fix first, Minor under Worth fixing, Nit under Polish. A group with no findings gets no heading.
- Every finding from step 3 appears. A screen with many findings gets a long report.
- Use plain words. Describe a user by role ("someone on a phone who gets interrupted") and a problem by what the user meets. Scores, severity words, and the rubric's item and heuristic names stay in your working notes.
- Name the exact element and the exact change.

**Done when** the count of findings in the report equals the count from step 3, and each one says where it is, what is wrong, and the fix.

## 5. Offer the handoff

After the report, ask one question through the harness question prompt (`list-nesting.md`): whether to hand the Fix first findings to `design`. Offer handing over those findings, handing over every finding, or stopping here. When Fix first is empty, ask about the findings that remain. On a yes, load the `design` skill and give it the chosen findings as its request.

**Done when** the user has answered and the chosen findings have gone to `design`, or the report had no findings to hand over.
