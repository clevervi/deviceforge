# Publishing to GitHub

Target repository: `clevervi/deviceforge`.

## Identity

Run inside the repository:

```bash
git config user.name "clevervi"
git config user.email "adriandariov@gmail.com"
```

Do not use `--global` unless you intentionally want this identity for every repository.

## Authentication check

```bash
gh auth status
```

The active account must be `clevervi` with `repo` and `workflow` scopes. Never paste a token into a
tracked file, commit message, issue, or log.

## Create the repository and push

If the repository does **not** exist:

```bash
git init -b main
git add .
git commit -m "chore(repo): bootstrap DeviceForge workspace"
gh repo create clevervi/deviceforge \
  --public \
  --source=. \
  --remote=origin \
  --description "Open Rust platform for mobile device discovery, diagnostics, and maintenance"
git push -u origin main
```

If it already exists:

```bash
git remote add origin https://github.com/clevervi/deviceforge.git
git push -u origin main
```

Verify:

```bash
gh repo view clevervi/deviceforge --json name,visibility,url,defaultBranchRef
git remote -v
git log --oneline --decorate -5
```

## Tags and releases

```bash
git tag -a v0.1.0 -m "DeviceForge 0.1.0"
git push origin v0.1.0
```

The release workflow runs on `v*` tags and attaches the platform binaries to a GitHub Release.

## Branch protection

`main` requires a pull request before merging. Required checks:

- CI: `ubuntu-latest`, `windows-latest`, `macos-latest`, `Desktop (Windows)`
- Security: `RustSec audit`, `License and dependency policy`, `Desktop license policy`

Also require conversation resolution, disallow force pushes and deletion, and apply the rules to
administrators. Required approvals are zero so the sole maintainer can merge their own green PRs;
CODEOWNERS is advisory until a second maintainer joins.

## Release checklist

1. Update `CHANGELOG.md` and the version in the workspace, desktop package, and Tauri config.
2. Open a release PR; wait for CI and Security on the merge commit.
3. Tag the release from the merged `main` commit: `git tag -a vX.Y.Z -m "DeviceForge X.Y.Z"`.
4. Push the tag and verify the release workflow assets: CLI archives and the Windows NSIS installer.
5. Record pending hardware validation, unsigned-installer status, and known limitations in the
   release notes.
6. Do not describe a `HARDWARE_PENDING` path as hardware-validated.

## Actions permissions

- Default workflow permissions: read-only.
- Release workflow: `contents: write` only.
- Do not add long-lived cloud credentials. The project has no paid cloud dependency.

## If `gh` is unavailable

1. Create the empty public repository in the GitHub web UI.
2. Add the remote and push as shown above.
3. Verify with `git ls-remote origin`.
4. Add branch protection and Actions permissions in the repository settings.

Never claim publication until `gh repo view` or `git ls-remote` confirms it.
