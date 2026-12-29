# Changes

If your pull request requires a version bump, add a Markdown file with a descriptive name in this folder, such as `fix-menu-wrapping.md`. Skip the change file for CI-only changes.

```md
---
"tebiki": patch:bug
---

Fix text wrapping for long command names in narrow menus.
```

Choose a [semantic version](https://semver.org/) bump and write a short summary for the changelog.

- Use `patch` for backward-compatible bug fixes.
- Use `minor` for backward-compatible features.
- Use `major` for incompatible API changes.

Append a tag to the bump with `bump:tag`, as in `patch:bug`. Choose from `feat`, `enhance`, `bug`, `perf`, `changes`, `sec`, `deps`, and `breaking`. If you omit the tag, [Covector](https://github.com/jbolda/covector) uses `changes`.
