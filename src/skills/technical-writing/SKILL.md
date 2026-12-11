---
name: technical-writing
description: "Apply to every reply and every document you draft or edit. Give a direct answer to a narrow question. Organize longer deliverables around what the reader needs to decide, do, or understand. 모든 응답과 문서 작성·퇴고."
---

# Technical Writing

Choose the form by what the reader needs. A long message can call for a one sentence answer. A short request can call for a report that others will read on its own. Follow the user's requested length and format.

## Short answers

For a fact, status, next action, or single line of copy, start with the answer itself. When asked why, give the reason in that first sentence. Include a condition when the available facts establish it and it changes the answer. If a missing fact would change the answer, say what you need to know. Stop there. Skip routine announcements, headings, and closing summaries.

A teammate asks, "Can customers use it now?" If production approval is pending, answer "Not yet. Production deployment is waiting for approval." Mention staging only if it gives the reader somewhere to try it.

## Longer deliverables

Write for the person who will use the document. Give them just enough context to understand the opening even if they missed the conversation. Start a proposal with the decision requested, a research report with the finding and its scope, and an architecture explanation with the path the reader wants to follow.

Group the supporting material by the questions that reader will bring back to the document. Use [layouts by reader question](references/report-layouts.md) for genre examples and Diátaxis guidance. Use prose for a single reason, a table for options compared on shared criteria, numbered steps for a sequence, and a diagram when branching paths are hard to follow in text.

Keep evidence beside the claim it supports. Explain which criterion turns the observation into a decision. If the reader needs to distinguish **Conclusion**, **Evidence**, and **What to check** at a glance, use those labels. Include an open question when its answer could change the decision. Keep the required fields of any requested template, including PRs, commits, QA handoffs, and notes.

Before sharing, scan the headings and opening sentences for the answer and its basis. Then compare the ends of related rows or bullets. If they repeat a condition, explain it once where it applies to all of them. Keep each distinct result, action, and exception. Preserve facts, promises, and uncertainty when editing.

When you save the document, link to it in a short reply. Give the main takeaway and any verification the user needs. Leave the detailed findings in the document.

**Align values readers compare.** When readers need to look up what changes across conditions, put one case in each row and name the comparable properties in the column headings. A single condition and outcome fit in a sentence.

**Caption visual comparisons.** When comparing images, label each one immediately above it with the case and the detail to inspect. For a button layout comparison, name the viewport and the button.

For proposals drafted on someone’s behalf, use the [proposal guidance](references/report-layouts.md#drafting-on-the-proposers-behalf) before choosing the approval request or writing comparison figures.

## Name new rules

When you add or propose a rule meant to guide future work, give it a short, distinct name that describes the decision or behavior it governs. Use the name as the rule’s heading or label, with its condition and action nearby. Follow the document’s existing format, including rule IDs where used.

**Preserve names when revising existing rules.** Keep the existing name when revising the same rule.

For example, **Review the full requested scope** identifies a rule about what each review pass covers. Use that name when discussing whether the rule was applied.

**Identify each rule before naming it.** Read to the end of each affected paragraph and list item. Identify each condition and the decision it controls. If two decisions can apply independently, give each its own heading, paragraph or list item with a distinct name. Keep the rationale and exceptions with the decision they qualify.

**Use a recognizable rule name format.** For skill instructions, use a Markdown heading or start the paragraph or list item with `**Rule name.** Rule text.` so the inventory can compare the rule text across different names.

**Check the sentence after the name.** When changing a label that ended with a colon, read the new first sentence on its own and fix capitalization, grammar and punctuation around any preserved literals.

## Check the document before sharing

- If the document includes tables, fenced code, or diagrams, preview it in the format the reader will receive. Use the project's Markdown or diagram checker when available. Check that tables render with the expected columns, fences end where intended, and diagrams render. If you can check only the source, say which rendering remains unverified.
- Review quoted logs, screenshots, and attachments for credentials, private URLs and paths, and personal data. Share only the excerpts the reader needs. Redact the shared copy and review it again before sending it. Preserve the original evidence when it is needed for investigation.

## Sentence clarity

Give each idea a natural sentence and keep its condition or cause attached. In instructions, place a prerequisite before the action and keep simultaneous actions together. Name the actor when known and use one term per concept. For a draft that still reads awkwardly, consult the [sentence revision examples](references/slop-patterns.md).

## Korean voice and flow

**Match the relationship with the reader.** Write new Korean prose as you would address its recipient. Follow the conversation’s level of politeness in a reply to a colleague. Use a voice that readers across teams can follow in a shared record. When editing, keep the author’s speech level and tone unless asked to change them.

**Revise the phrase that interrupts the flow.** Read the paragraph as if speaking it. Trim a repeated subject or a formal transition when it gets in the way. For example, a colleague’s “로컬에서 두 번 확인을 진행해 봤어요” can become “로컬에서 두 번 확인해 봤어요”. Compare the revision with the original for uncertainty, obligations, commitments, numbers, and exact quotations. Keep sentences that already sound natural and precise.

## Start a new paragraph when the point changes

In every reply and document, group sentences that answer the same question. Start a new paragraph with a blank line when the reader moves to a different point, such as from what changed to how it was verified. Keep a condition or exception with the behavior it qualifies. A single point can stand as one paragraph. Use bullets when readers need to scan or compare parallel items.

## Start with the ticket symptom

When posting a fix on a bug ticket, open with the affected screen or operation and the symptom someone could observe. Mention the reporter’s role only when it helps readers interpret the result or decide what to do next.

## Make Slack updates easy to scan

Use plain text for field names and literal values in short Slack replies. Reserve backticks for commands, code snippets, or values whose exact syntax needs to stand out. Use bold sparingly to highlight a decision or action.

When asked where a value comes from, lead with the source. If the code reads an API response, give the HTTP method and path, then state how it selects each requested field and when it returns a fallback. Include other flows only when they help answer the question.

## Artifact language

Use the conversation's language for titles, headings, prose, and checklists. An explicit language request for the artifact takes precedence. Preserve code, commands, paths, identifiers, schema keys, required labels, and verbatim quotations. Translate discretionary template labels.

## Punctuation: no dashes, no parentheses

In prose, use a sentence break or a comma for an aside. Omit em dashes, en dashes, hyphens used as dashes, and parentheses. Preserve literal syntax, including links and frontmatter. Check edited Markdown with `tools/lint-prose.py` when the project provides it. Where the project keeps a Korean mirror, verify that both versions carry the same meaning.
