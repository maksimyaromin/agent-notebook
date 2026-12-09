---
title: Release a version
description: How a version of agent-notebook is published to npm and GitHub releases, and what to do when only part of it was published.
---

A version goes out when you push its tag. The Release workflow, `.github/workflows/release.yml`, builds the binary for five platforms, attaches the binaries to a GitHub release with their checksums, and publishes the npm packages. The GitHub release and the npm publication are separate jobs that run after the build, so one can succeed while the other fails, and you check each one on its own.

## What a release ships

The npm package `@supolka/agent-notebook` is a launcher script for Node.js 20 or later. The binary comes in one package per platform, and the launcher lists these as optional dependencies: `@supolka/agent-notebook-darwin-arm64`, `-darwin-x64`, `-linux-x64`, `-linux-arm64` and `-win32-x64`. npm installs the one that fits the machine, and the launcher finds it and passes it the command line. No script downloads anything and nothing runs at install time. On a platform with no package, the launcher refuses and names the source build, `cargo install --git https://github.com/maksimyaromin/agent-notebook anb`.

The Linux binaries are linked statically against musl, so they need no C library from the system. Before anything is published, the build runs each one in a Debian 12 container, which uses glibc, and in an Alpine container, which uses musl.

[GitHub releases](https://github.com/maksimyaromin/agent-notebook/releases) have the same binaries for use without Node.js. Each release has one archive per platform, named `anb-<tag>-<platform>.tar.gz` (`.zip` for Windows), and a `SHA256SUMS` file. The release is titled `anb <tag>`, and its notes are the tag's entry in `CHANGELOG.md`.

## Versions and tags

The Cargo workspace, every package under `packages/` and the pins the launcher puts on its platform packages all have the same version. It moves by [semantic versioning](https://semver.org/): a patch for a compatible fix, a minor for new behaviour or a changed default, a major for an incompatible change. Before 1.0, a minor version may carry an incompatible change, and its release notes say how to upgrade.

A tag is the release date followed by the whole package version: `vYYYY.MM.DD.MAJOR.MINOR.PATCH`. Package version 0.9.0 released on 12 September 2026 is `v2026.09.12.0.9.0`. A second release on the same day differs by its version. npm versions stay plain semantic versions. The commands below use that tag and that version, as the usage line of `changelog-notes.sh` does. Put yours in their place.

## Prepare a release

Raise the version in one change, in these files:

- `version` under `[workspace.package]` in `Cargo.toml`.
- `version` in every `packages/*/package.json`.
- The five pins under `optionalDependencies` in `packages/agent-notebook/package.json`.
- `Cargo.lock`, whose entries for the workspace crates have the same version. `./scripts/check.sh` builds with `--locked` and fails while the lock has the old one.

Then:

```sh
sh scripts/release/check-versions.sh
```

It prints `ok: every manifest is at <version>`, or one line for each manifest and each pin that holds a different version.

A page rendered from a fixture shows the version, because `anb setup` writes it into `config.toml` as `min-version` and into the CI job it writes. Render those pages again with `./scripts/docs-reference.sh`, as [Change agent-notebook](./change-agent-notebook.md#text-that-moves-with-code) describes, or `./scripts/check.sh` fails on them.

Write the release's entry in `CHANGELOG.md` under a heading that ends with the tag, `## agent-notebook v2026.09.12.0.9.0`. Open it with what the release changes for a user. Then add whichever of the `New`, `Improved`, `Fixed` and `Upgrade notes` sections apply. Name the package version and the pull requests. The workflow uses this entry as the release notes and refuses a tag without one. To see what it will use:

```sh
sh scripts/release/changelog-notes.sh v2026.09.12.0.9.0
```

It prints the entry, or prints `CHANGELOG.md has no entry for v2026.09.12.0.9.0` and exits 1.

Merge the change as [Change agent-notebook](./change-agent-notebook.md#commit-and-pull-request) describes.

## Dry runs

Nothing is published to npm unless the repository variable `RELEASE_DRY_RUN` is exactly `false`. With any other value, or with no value, every step runs and `npm publish` runs with `--dry-run`. A run started by hand from the Actions tab has a `dryRun` box, ticked by default. Unticking it proposes a publish, but the variable still decides.

The GitHub release job reads neither setting. A pushed tag creates a GitHub release even in a dry run. A run started by hand on a branch creates no release.

npm never accepts a version a second time, so a tag that should publish needs a version the registry has never seen.

## Tag and push

On the merged commit, check the tag against `Cargo.toml` first:

```sh
sh scripts/release/check-tag.sh v2026.09.12.0.9.0
```

It prints `ok: v2026.09.12.0.9.0 names package version 0.9.0`. A tag in another form is refused with the form to use. A tag whose version differs from `Cargo.toml` is refused with the version `Cargo.toml` holds. The workflow runs the same check. Then:

```sh
git tag v2026.09.12.0.9.0
git push origin v2026.09.12.0.9.0
```

## What release.yml does

The build runs five jobs, one per platform: macOS on arm64 and x64, Linux on x64 and arm64 (musl), and Windows on x64. Each Linux job runs `scripts/release/check-linux-binary.sh` on its binary. The release stops unless `anb --version` prints the version in `Cargo.toml` in both containers.

The GitHub release job runs only for a tag. It checks the tag, packs the archives and `SHA256SUMS`, and takes the notes from `CHANGELOG.md`. Then it creates the release, or uploads the assets over the old ones when a release already exists for the tag. It needs the `contents: write` permission it declares.

The npm job runs in the environment named `npm` with `id-token: write` and publishes through npm's Trusted Publishing, so no npm token is stored in the repository. For a tag, it checks the tag and the changelog entry again. It puts each binary into its platform package, runs `check-versions.sh`, and runs the launcher against the Linux x64 binary with `--version`. Then it publishes the five platform packages, and the launcher last, so that a launcher on the registry never points at a version that is missing.

## Check what was published

Look at the build, the GitHub release and the npm job one by one. The GitHub release should hold five archives and `SHA256SUMS`. The registry should hold the launcher and the five platform packages at the new version. Then, from an empty directory, run the published launcher at that exact version:

```sh
npx -y @supolka/agent-notebook@0.9.0 --version
```

It prints `anb 0.9.0`.

## When only part was published

A rerun of the GitHub release job keeps the release and uploads the assets again over the old ones. The notes stay as the first run wrote them. To correct the notes, edit the release on GitHub.

The npm job publishes the six packages in a fixed order and stops at the first failure, and the workflow cannot take a published package back. What to do next depends on what the registry holds at the new version, so find that out first.

- Nothing. The job failed before its first `npm publish`, for example at `check-versions.sh` or at the launcher test. A rerun of the job publishes all six as the first run would have.
- Some packages but not the launcher. npm refuses a version it already has, so a rerun stops at the first package the earlier run published. Release the next patch version instead, with its own changelog entry and tag.
- The launcher. It goes last, so its platform packages are there too, and the npm part of the release is complete.

## Publish a package npm does not have yet

The workflow publishes only through a Trusted Publisher, and npm configures one only for a package it already has. A new package, such as one for a new platform, goes out the first time from a maintainer's machine:

1. Run the Release workflow and note the id of the run. `gh run list --workflow release.yml` lists it.
2. `sh scripts/release/fetch-binaries.sh <run-id>` places that run's binaries in their package directories.
3. `sh scripts/release/publish.sh` makes a dry run of every package, and `--publish` publishes. Its header says what it needs to authenticate. It walks every package directory in the workflow's order and stops at a version that exists, as the workflow does.
4. On npm, configure the new package's Trusted Publisher for this repository, the workflow `release.yml` and the environment `npm`.

A new platform also needs an entry in every list of platforms: the build matrix and the two loops in `release.yml`, `pack-assets.sh`, `fetch-binaries.sh` and `publish.sh` under `scripts/release/`, the `PACKAGES` map in `packages/agent-notebook/bin/anb.js`, and the launcher's `optionalDependencies`.

## When a documentation change goes live

The documentation is deployed by its own workflow, `.github/workflows/pages.yml`, and never by a release. A push to `main` that touches `docs/`, `apps/docs/`, `package.json`, `pnpm-lock.yaml`, `pnpm-workspace.yaml`, `.nvmrc` or the workflow itself builds the site and uploads it to Cloudflare Pages. So a merged page describes `main`, which may be ahead of the version npm serves. A pull request builds and checks the site in CI and deploys nothing. A run started by hand deploys the site again.

The upload uses two repository secrets, `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`. Only `CLOUDFLARE_API_TOKEN` decides whether the upload runs. Without it, the run builds the site, skips the upload and leaves the notice "Built, not deployed".
