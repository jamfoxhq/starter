# Jamfox starter

A small, complete [Jamfox](https://jamfox.com) game to make a new game from: rock, paper, scissors
for two players, with anyone else who joins watching. Each player throws a hand in secret; once
both have, everyone sees both hands and the winner scores a point.

To make a game from it, follow the steps at https://docs.jamfox.com/start.md. The guide's index,
for finding any other page, is https://docs.jamfox.com/llms.txt.

## What is here

- `jamfox.toml`: the game's actor type, its page and its catalogue entry, whose title and
  tagline are placeholders to replace.
- `Cargo.toml` and `Cargo.lock`: the cargo workspace, which pins the Rust SDK by a tag.
- `table/`: the actor type `table`, the game's rules, in `src/main.rs`, and their tests, in
  `src/tests.rs`.
- `ui/`: the page, plain HTML and JavaScript with no build step.
- `ci.sh` and `.github/`: the checks CI runs on every push and pull request, and a deploy on a push
  to `main` once the repository has a `JAMFOX_API_KEY` secret and `jamfox.toml` names a game.

## Commands

```sh
jamfox build     # build the actor and collect the page
jamfox test      # run the tests in the sandbox the actor runs in
jamfox serve     # play it locally: open the address it prints, and again with another ?player=
jamfox deploy    # once jamfox.toml has game = "<handle>/<slug>", with JAMFOX_API_KEY set
```

Run `./ci.sh` before pushing: it runs what CI runs, the formatting check, clippy and the tests.

Never put the deploy key in the repository: keep it in a file outside the project, or in CI as the
`JAMFOX_API_KEY` secret.

## Licence

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT licence](LICENSE-MIT), at your option.
