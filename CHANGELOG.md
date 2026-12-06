# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

### Fixed

- Allow `null` responses from the `userStarState` info endpoint in `UserStarState`, `Client::user_star_state`, `AsyncClient::user_star_state`, and the live fixture catalog (`Option<info::UserStarState>`).
