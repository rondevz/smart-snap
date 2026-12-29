# GitHub Issues

Track tasks and specifications in GitHub Issues. Check the repository with `git remote -v` or specify it explicitly with `-R rondevz/smart-snap`.

## Operations

- List and read issues with `gh issue list --state open` and `gh issue view <n> --comments`.
- Create an issue with `gh issue create --title "…" --body "…"`.
- Comment with `gh issue comment <n> --body "…"`.
- Add or remove [labels](triage-labels.md) with `gh issue edit <n> --add-label "…"` or `--remove-label`.
- Close an issue manually with `gh issue close <n> --comment "…"`.

Use GitHub relationships for sub-issues and blockers. If unavailable, include `Part of #<n>` or `Blocked by: #<n>` in the issue description.

Exclude pull requests from request triage.

**PRs as a request surface: no.**
