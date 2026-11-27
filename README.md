<div align="center">

# xhelp

**Your own cheatsheets, one command away.**

A small terminal tool that shows the commands and shortcuts *you* keep forgetting,
written by you, in plain text files, synced with git.

[![CI](https://github.com/mrkuko/xhelp/actions/workflows/ci.yml/badge.svg)](https://github.com/mrkuko/xhelp/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/mrkuko/xhelp?color=4c8&cacheSeconds=600)](https://github.com/mrkuko/xhelp/releases/latest)
![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust)
![Linux](https://img.shields.io/badge/Linux-supported-success?logo=linux&logoColor=white)
![Windows](https://img.shields.io/badge/PowerShell%20%26%20cmd-supported-success?logo=windows&logoColor=white)
![Dependencies](https://img.shields.io/badge/dependencies-2-blue)

<img src="docs/demo.svg" alt="xhelp git showing two sections of git commands" width="760">

</div>

---

## Why

`man` pages tell you everything. `xhelp` tells you **the 20 lines you actually need**,
in your own words, the way you wrote them down the last time you figured it out.

- **Plain text topics.** One `.xh` file per topic, readable and editable anywhere.
- **Template → edit → save.** `xhelp new` gives you a file to fill in, `xhelp add` stores it.
- **Smart pager.** Long topics are paged by section, so a section is never cut in half.
- **Git sync.** Keep the same cheatsheets on every machine with `xhelp sync`.
- **Runs everywhere.** One small binary for Linux terminals, PowerShell and cmd.

<img src="docs/list.svg" alt="xhelp listing the topics" width="620">

## Install

Download from the [latest release](https://github.com/mrkuko/xhelp/releases/latest).
Every build is one static binary with no dependencies.

| System | File | Install |
|---|---|---|
| Debian, Ubuntu | `xhelp_*_amd64.deb` / `arm64` | `sudo apt install ./xhelp_*.deb` |
| Fedora, openSUSE | `xhelp-*.x86_64.rpm` / `aarch64` | `sudo dnf install ./xhelp-*.rpm` (openSUSE: `sudo zypper install ./xhelp-*.rpm`) |
| Arch Linux | `xhelp-*-x86_64.pkg.tar.zst` / `aarch64` | `sudo pacman -U xhelp-*.pkg.tar.zst` |
| any Linux | `xhelp-*-linux-x86_64.tar.gz` / `aarch64` | unpack, copy `xhelp` to `~/.local/bin` or `/usr/local/bin` |
| Windows | `xhelp-*-windows-x86_64.zip` | unzip, put `xhelp.exe` in a folder on your `PATH`; works in PowerShell and cmd |
| macOS (Apple silicon and Intel) | `xhelp-*-macos-universal.tar.gz` | unpack, `sudo mv xhelp /usr/local/bin/` |

> **macOS:** the binary is not signed. If macOS blocks it, run
> `xattr -d com.apple.quarantine /usr/local/bin/xhelp` once.

Checksums for every file are in `SHA256SUMS` on the release page.

### Build from source

You need [Rust](https://rustup.rs) (stable).

```sh
git clone https://github.com/mrkuko/xhelp.git
cd xhelp
cargo install --path .
```

This puts `xhelp` in `~/.cargo/bin` (Linux) or `%USERPROFILE%\.cargo\bin` (Windows),
which rustup already adds to your `PATH`. On Windows, building needs the MSVC build tools
(rustup offers them during install).

## Quick start

```sh
xhelp                  # list your topics and the commands
xhelp git              # show a topic
xhelp g                # a unique start of the name is enough
```

Write a new topic:

```sh
xhelp new docker       # writes ./docker.xh, a template with examples
# ...edit docker.xh in any editor...
xhelp add docker.xh    # saves it into your topics
xhelp docker
```

Change an existing one:

```sh
xhelp export git       # copies it out to ./git.xh
# ...edit...
xhelp add git.xh       # saves it back (overwrites the stored one)

xhelp edit git         # or edit the stored file directly in $EDITOR
```

## Commands

| Command | What it does |
|---|---|
| `xhelp` | List topics and usage |
| `xhelp <topic>` | Show a topic (a unique prefix is enough) |
| `xhelp new <topic> [file]` | Write a template to fill in (default `./<topic>.xh`) |
| `xhelp add <file> [topic]` | Save a file into your topics (name defaults to the file name) |
| `xhelp export <topic> [file]` | Copy a stored topic out to edit it |
| `xhelp edit <topic>` | Open the stored topic in `$VISUAL` / `$EDITOR` |
| `xhelp rm <topic>` | Delete a topic (asks first) |
| `xhelp sync [git-url]` | Pull and push topics with git |
| `xhelp path` | Show where topics are stored |
| `xhelp -test` | A long fake story to try the pager |

`-f` overwrites existing files and skips the delete question.

### Pager keys

When a topic is taller than the terminal, it opens in a pager:

| Key | Action |
|---|---|
| `→` `↓` `d` `n` `Space` `Enter` `PgDn` | Next page |
| `←` `↑` `a` `p` `b` `PgUp` | Previous page |
| `Home` / `End` | First / last page |
| `q` `Esc` `Ctrl+C` | Quit |

Piped output (`xhelp git | grep stash`) is printed plainly, without colors or paging.

## The `.xh` format

Every line is one of these. Blank lines are ignored.

| You write | It shows as |
|---|---|
| `@ text` | The description in the topic list (not shown in the topic) |
| `# TEXT` | Section title: `== TEXT ==` |
| `command :: description` | A row: command in green, description dimmed beside it |
| `command` | A row without a description |
| `> text` | A dimmed note |
| `// text` | A comment, never shown |
| `\` + any line | The line as it is, so a row can start with `#` `@` `>` or `//` |

Example:

```text
@ Docker: containers and images

# CONTAINERS
docker ps -a                  :: list all containers
docker exec -it <name> sh     :: shell inside a running container
docker logs -f <name>         :: follow the logs
> add --rm to docker run and the container is deleted when it stops

# CLEANUP
docker system prune           :: remove stopped containers, unused networks, dangling images
```

Notes:

- Only the **first** ` :: ` splits a row, so a description may contain `::` again.
- Pipes, `<placeholders>`, `[optional]` and quotes are shown exactly as written.
- Alignment in the file doesn't matter: rows are lined up when shown.
- Each `#` section is a page unit: if it fits on the screen, the pager never splits it.

## Sync between machines

Topics are just a folder, so git takes care of syncing.

1. Create an **empty, private** repository (GitHub, GitLab, anywhere).
2. On your first machine:
   ```sh
   xhelp sync git@github.com:<your-user>/my-cheatsheets.git
   ```
   This turns your topics folder into a repo and uploads it.
3. On every other machine, run the same command. It downloads your topics.
   Whatever topics that machine had before are moved to an `xhelp-backup-<time>` folder next to it, so nothing is lost.
4. From then on, just:
   ```sh
   xhelp sync
   ```

When the folder is a git repo, `add`, `edit` and `rm` also make a local commit,
so every change has history and can be undone with plain git.

## Where topics live

| System | Folder |
|---|---|
| Linux | `~/.local/share/xhelp` |
| Windows | `%APPDATA%\xhelp` |
| Anywhere | `XHELP_DIR` environment variable, if set |

On first run the folder is created with one starter topic, `example` (terminal basics and a model for your own).
Delete it with `xhelp rm example` when you don't need it.

Colors turn off automatically when output is not a terminal, or when `NO_COLOR` is set.

## Project layout

```text
src/
  main.rs     commands
  topic.rs    .xh parser, template, rendering
  pager.rs    section-aware pager (crossterm)
  store.rs    topics folder and git
topics/       the starter topic built into the binary
packaging/    .deb / .rpm / Arch packages (nfpm) and release archives
.github/      CI on every push, releases on every tag
assets/       the -test story
docs/         README images
```

Built with [crossterm](https://github.com/crossterm-rs/crossterm) for the terminal
and [dirs](https://github.com/dirs-dev/dirs-rs) for the data folder. That's all.
