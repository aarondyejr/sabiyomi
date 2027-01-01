<div align="center">

<img src="src-tauri/icons/icon.png" width="112" alt="">

# Sabiyomi

A free manga reader for your desktop.

[![Latest version](https://img.shields.io/github/v/release/aarondyejr/sabiyomi?color=9c3b2e)](https://github.com/aarondyejr/sabiyomi/releases/latest)
[![Build status](https://img.shields.io/github/actions/workflow/status/aarondyejr/sabiyomi/ci.yml?branch=master)](https://github.com/aarondyejr/sabiyomi/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/aarondyejr/sabiyomi?color=555)](LICENSE)

**[Download for Windows and Linux](https://github.com/aarondyejr/sabiyomi/releases/latest)**

<img src="docs/library.png" width="900" alt="A library of seven manga in Sabiyomi. A yellow band on each cover shows the chapter and page you're on">

</div>

## Features

- Search [MangaDex](https://mangadex.org) and read right in the app
- Pick up on the page where you left off, in every manga
- Keep every chapter you finish loading, so you can read it again offline
- Choose between groups when a chapter has more than one translation
- No account, no ads

<img src="docs/screenshot.png" width="900" alt="A manga's page in Sabiyomi, with its cover, its chapters and a button to continue chapter 52">

*Sabi* (錆, rust) + *yomi* (読み, reading).

## Install

Get the newest version from the [Releases page](https://github.com/aarondyejr/sabiyomi/releases/latest):

| System                 | File                   |
|------------------------|------------------------|
| Windows 10 or 11       | ends in `-setup.exe`   |
| Ubuntu, Debian or Mint | ends in `.deb`         |
| Other Linux            | ends in `.AppImage`    |

**On Windows**, you may see "Windows protected your PC", because Sabiyomi is still new to it. Click **More info**, check
that the publisher is **Aaron Dye Jr**, then click **Run anyway**. If you'd rather not, you can build it yourself below.

**On Linux**, you need a system from 2024 or later, such as Ubuntu 24.04. The AppImage has to be made executable first:

```sh
chmod +x Sabiyomi_*.AppImage
```

Sabiyomi asks GitHub for the newest version each time it starts, and shows a link at the top if you don't have it. It
doesn't update itself yet, so install the newer version over the old one. Your library stays.

Sabiyomi is still new, so expect some rough edges. If you run into one, please [report it](https://github.com/aarondyejr/sabiyomi/issues).

## Planned

- [ ] Open local CBZ files
- [ ] Choose a language other than English
- [ ] Connect a MyAnimeList account

## Build it yourself

You'll need:

- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org) 22.17 or newer
- The [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system

Get the code and start the app in development mode:

```sh
git clone https://github.com/aarondyejr/sabiyomi.git
cd sabiyomi
npm install
npm run tauri dev
```

The first run is slow because Cargo compiles every dependency.

To build your own installer:

```sh
npm run tauri build
```

The finished files go in `target/release/bundle/`.

## How it works

Rust handles the network requests, rate limiting and caching. Tauri shows the window, and SvelteKit draws the interface. All MangaDex requests go
through Rust, because MangaDex doesn't allow other sites' pages to call its API or load its images directly.

## Credits and content

Manga data and images come from the [MangaDex](https://mangadex.org) API. Chapters are the work of their creators and of
the scanlation groups that translate them. Please support official releases when you can.

The screenshots show *Fights Breaking Through The Heavens*, *Limit Breaker*, *Martial Peak*, *Overgeared*, *Release That
Witch*, *Tales of Demons and Gods* and *The King's Avatar*. Their covers belong to their creators.

Sabiyomi is an unofficial project and is not affiliated with MangaDex. It has no ads or paid features, and this
repository does not contain or host any manga.

## License

Copyright (C) 2026 Aaron Dye

Sabiyomi is free software, licensed under the [GNU General Public License v3.0](LICENSE). You can use, change and share
it, but if you distribute a modified version, you have to share its source code under the same license. It comes with no
warranty.

The license covers Sabiyomi's code, not the manga you read with it.