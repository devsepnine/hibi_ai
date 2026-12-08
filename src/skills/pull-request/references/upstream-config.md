# Upstreaming a Config Improvement

Feed what a session taught back into the config that ships to other users. The
PR's value is not the diff but the evidence and the blast radius, because a
reviewer cannot judge a rule change without knowing what failed and who it
reaches.

This is the config-contribution case of the `pull-request` skill. Title, body,
and branch conventions come from that skill; what follows is what this case adds
on top.

## 1. Locate the source

Most people install this config and never clone the repo, so do not assume a
checkout exists.

1. **Identify the install source.** Read the upstream URL from `source` in `~/.hibi/install.json`. Its `version` identifies the installer release and `target` identifies the CLI this manifest describes.
2. **Local clone**: a git remote pointing at that source, checked with `git remote -v`. Use it.
3. **No clone**: say so plainly, name the upstream from the manifest, and offer `gh repo fork <owner>/<repo> --clone`. The change already exists in the user's installed config; the fork is only the vehicle for review.
4. **They would rather not fork**: write the proposal to a file in their home or scratchpad directory and point them at the repository's issues page. An idea in an issue beats an idea lost at session end.
5. **No manifest either**, because it was installed before manifests existed: fall back to `https://github.com/devsepnine/hibi_ai` and mention that reinstalling records provenance for next time.

## 2. Collect candidates

Cover every installer-managed item for the selected CLI. Read its receipt from `~/.hibi/content.claude.json` or `~/.hibi/content.codex.json`. For each catalog item, identify its source at the recorded `commit` and `digest` and compare it with the installed destination. Use the bundled release tag when the manifest target and bundled installation history match the item. If the baseline cannot be established, mark the difference as unverified.

Then subtract the noise, or a real invocation drowns in it:

- **`-ko.md` files and `*/workspace/` subtrees never install by design.** They appear as "missing locally" on every diff. They are exclusions, not gaps.
- **Not every local file came from this repo.** `~/.hibi/sources.yaml` can add other git or local sources, and users write their own skills. Anything outside this repo's install surface is not a candidate no matter how good it is. The manifest already separates this: `components` lists only what came from the bundled source, and any other contributing source appears under `other_sources`.
- **Session evidence** counts as a candidate too: corrections the user made, guidance that was missing when it was needed, defects found in shipped docs such as a wrong path or a rule contradicting another.

## 3. Gate each candidate

A candidate ships only if it passes all four. State the verdict per candidate:
rejections are as useful as approvals.

1. **Generalizable**: does it help a user on a different stack or project? Repo-specific guidance belongs in that project's `CLAUDE.md`; personal preference belongs in `MEMORY.md`. Neither belongs upstream.
2. **Evidenced**: can you cite what actually failed or was corrected? An opinion without a trace is a note, not a PR.
3. **Tier-appropriate**: assign the tier on the `do-178c` skill's A to E scale. Always-on guides such as `CLAUDE.md` and `AGENTS.md` load in every session for every user, so they sit at B: require the evidence, at least one alternative considered, and the shortest wording that works. Conditionally loaded skills, commands, and agents clear a lower bar.
4. **Reversible**: wording reverts cleanly; a rule that changes user habits does not fully revert once released. The harder it is to take back, the higher the bar.

## 4. Shape it to house conventions

- **Both twins**: every file has an English original and a `-ko.md` twin, and only the English one installs. KO twins therefore must never reference `-ko` asset paths.
- **One source of truth**: detailed policy lives in one skill; `CLAUDE.md` / `AGENTS.md` carry a single pointer line. Duplicating detail across both is the failure mode to avoid.
- **Codex sees only skills and `AGENTS.md`**: a method that Codex users need belongs in a skill, not in a command, because commands install for Claude only. Reference skills by name in `AGENTS.md`, never by slash-command syntax.
- **An approved skill improvement needs its twin**: `skill-improvement` proposes changes for review. A change approved for distribution belongs under `src/skills/<name>/` with its `-ko.md` twin.
- Commit hygiene per the `commit-rules` skill.

## 5. Ask before anything leaves the machine

Show what would be shared, meaning the diff plus the evidence lines, and ask whether to
upstream it. This is a question, not a step, for two reasons:

- **The evidence comes from a real session**, so it can carry an employer's code, internal paths, ticket IDs, or customer names. Describe the general shape of what failed, never the proprietary detail; if the failure cannot be described without it, say the evidence needs rewriting first.
- **The upstream is public.** Once pushed, the content is public even if the branch is deleted afterwards.

## 6. Open the PR

Prepare the changes on `improve/<topic>` and show the diff. Commit one logical unit only on an explicit request for that commit. Before publishing, show what the public upstream will receive and confirm the specific push and PR creation with the user.

There is no ticket for a config change, so the title is the summary alone. The
ticket prefix is omitted, per the title rule in `SKILL.md`.

For each change, describe the evidence, tier, affected users, alternative considered, and rollback. After a merge to main and successful catalog publication, users can select the updated item for installation. Bundled installs receive the change when users install a release containing it.
