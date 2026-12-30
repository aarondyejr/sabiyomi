# Sabiyomi

A free manga reader for your desktop, built with Rust, Tauri and SvelteKit.

*Sabi* (錆, rust) + *yomi* (読み, reading).

> **Status: early development.** You can search, read and keep manga for offline. Expect some rough edges, and please
> [report any problems](https://github.com/aarondyejr/sabiyomi/issues) you run into.

<!-- Add a screenshot here once there is something to show:
![Sabiyomi reading view](docs/screenshot.png)
-->

## Roadmap

- [x] Download a chapter's pages by chapter ID
- [x] Reading view with page preloading
- [x] Remember your place in each chapter
- [x] Disk cache for pages
- [x] Refresh expired image server URLs automatically
- [x] Search MangaDex and browse chapters
- [ ] Open local CBZ files

## Install

### Download

Get the newest version from the [Releases page](https://github.com/aarondyejr/sabiyomi/releases/latest):

| System                 | File                   |
|------------------------|------------------------|
| Windows 10 or 11       | ends in `-setup.exe`   |
| Ubuntu, Debian or Mint | ends in `.deb`         |
| Other Linux            | ends in `.AppImage`    |

**On Windows**, you'll probably see "Windows protected your PC", because Sabiyomi isn't signed. Click **More info**,
then **Run anyway**. If you'd rather not, you can build it yourself below.

**On Linux**, you need a system from 2024 or later, such as Ubuntu 24.04. The AppImage has to be made executable first:

```sh
chmod +x Sabiyomi_*.AppImage
```

Sabiyomi doesn't update itself yet. To update, install the newer version over the old one. Your library stays.

### Build it yourself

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

Rust handles the network requests, rate limiting and caching. SvelteKit draws the interface. All MangaDex requests go
through Rust, because MangaDex doesn't allow other sites' pages to call its API or load its images directly.

## Credits and content

Manga data and images come from the [MangaDex](https://mangadex.org) API. Chapters are the work of their creators and of
the scanlation groups that translate them. Please support official releases when you can.

Sabiyomi is an unofficial project and is not affiliated with MangaDex. It has no ads or paid features, and this
repository does not contain or host any manga.

## License

Copyright (C) 2026 Aaron Dye

Sabiyomi is free software, licensed under the [GNU General Public License v3.0](LICENSE). You can use, change and share
it, but if you distribute a modified version, you have to share its source code under the same license. It comes with no
warranty.

The license covers Sabiyomi's code, not the manga you read with it.