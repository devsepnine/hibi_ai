# Designing comparative trials

## Choose cases with different correct outcomes

For a skill that exports selected records, a routine case exports two checked rows. Change one condition at a time. Move keyboard focus to a third row to test command scope. Remove access to one checked record to test the documented permission behavior. Ask for a critique of the exporter to test the boundary with a review skill.

Record the input, allowed resources and actions, expected owner, observable result and what counts as failure. Grade the resulting files or selected record IDs when available. Match a phrase only when the exact text is part of the contract.

## Run a fair comparison

Keep the model, prompt, fixture, tool access and surrounding instructions comparable. Give each run fresh context and its own copy of mutable data. Withhold the answer key and prior conclusions. Remove the target's automatic imports from the baseline as well as its entry point. If that cannot be isolated, describe the confound. Include a single neighboring skill or a combination as a comparator when the ownership question warrants it.

When both outputs export the right records, record a tie on correctness. Measure the extra cost if it changes the decision. When both fail, inspect the shared fixture and scoring rule before blaming the skill. A small sample can demonstrate a failure or a benefit on those inputs. State the number of cases and runs before making a broader reliability claim.

## Locate the change

The inventory requires `markdown-it-py` and `PyYAML`. In a Python environment with both packages installed, open the skill directory and run `python3 scripts/inventory.py /path/to/skills`. The JSON lists examined files, directories without entries, groups of identical bodies, and shared paragraphs with their file paths. Each list item is a separate candidate, including its wrapped continuation lines. Wrapped paragraphs include quoted lines that continue without a repeated `>` marker. Headings, table rows, fenced code and thematic breaks are excluded from paragraph candidates. The inventory excludes frontmatter and paired Korean mirrors, so review translations separately. Exit code 1 means no entries were found. Exit code 2 indicates invalid arguments, a missing parser or a read failure. Compare differently worded instructions, code and assets separately.

`matching_paragraphs` compares paragraph spelling and rendered content. Ordinary soft wraps can match a space. Hard breaks, code literals, inline HTML whitespace and resolved link targets retain their meaning. Read `matching_rule_bodies` for additional candidates that share text after a leading `**Rule name.**` label, including labels after checklist markers and labels containing inline code. This also finds the same text under a heading or in an unlabeled paragraph, including a checklist item. A Markdown hard line break after a rule name is supported. A change in checkbox state alone does not add a candidate. Rule body comparison normalizes equivalent inline Markdown and collapses ordinary prose whitespace and soft wraps. It preserves hard breaks, code literals, and link URLs. The comparison preserves whitespace in paragraphs that contain inline HTML. Each result shows one source spelling of the shared body, including its line breaks. When the source spelling and file list would produce identical results, `rendered_body` shows the comparison text with resolved URLs. Review each candidate in context, because an opening bold sentence can contain a condition or restriction.

**Audit names against decisions.** Review the full affected section, including list items that already have labels. Check that independently applicable decisions each have a name, and read the first sentence after each changed label on its own. Apply the rule naming guidance in `technical-writing` when available.

- A missing entry in the actual catalog points to packaging or discovery. A visible skill invoked explicitly that succeeds, coupled with an observed miss on an ordinary request, points to selection. Inspect the description and competing instructions.
- An invoked skill that reads a stale example or lacks a needed reference calls for tracing the resource path and resulting artifact. An unavailable service leaves the affected behavior unverified. Exercise any documented offline behavior separately.
- When two skills seem interchangeable, give them the same input and compare the requested output, side effects, unique exceptions and independently installed use. A shared paragraph can be intentional. A merge needs a surviving owner for every supported path.

For a repeated audit, keep the original failing fixture and add a new case after editing. Record enough of each run for a reader to see which observations led to a change and which checks remain open.
