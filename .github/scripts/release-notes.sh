#!/bin/sh
# Release notes (markdown) from conventional commit subjects.
#   sh .github/scripts/release-notes.sh TAG [PREV] [END]
# TAG   the tag being released. A full release (vX.Y.0[-alpha]) lists everything since the previous
#       full release; a nightly (vX.Y.Z, Z > 0) lists changes since the previous tag.
# PREV  override the start tag ("" = work it out). END  override the end (default TAG, e.g. HEAD).
# A suffix like "-alpha" is ignored when deciding full or nightly.
# DIST (env, optional) is the folder with the release files: the download table then shows their real names.
set -eu
TAG=${1:?tag}; PREV=${2:-}; END=${3:-$TAG}
REPO=${GITHUB_REPOSITORY:-mrkuko/xhelp}
VER=${TAG#v}
DIST=${DIST:-}

base=${TAG#v}; base=${base%%-*}
case $base in *.*.0) full=1 ;; *) full=0 ;; esac

if [ -z "$PREV" ]; then
  for t in $(git tag --list 'v*' --sort=-creatordate); do
    [ "$t" = "$TAG" ] && continue
    # only tags in this release's history (a nightly tagged on a feature branch is not)
    git merge-base --is-ancestor "$t" "$END" 2>/dev/null || continue
    if [ $full = 1 ]; then
      b=${t#v}; b=${b%%-*}
      case $b in *.*.0) PREV=$t; break ;; esac
    else
      PREV=$t; break
    fi
  done
fi

range=$END; [ -n "$PREV" ] && range="$PREV..$END"
# One subject per line: two messages typed into one commit subject ("... feat(x): ...") are split apart,
# and the version bump commits ("chore: release v...") are left out.
subjects=$(git log --no-merges --format=%s "$range" \
  | sed 's/ \(feat\|fix\|perf\|docs\|build\|ci\|chore\|refactor\|test\|style\)\([(:]\)/\n\1\2/g' \
  | grep -v '^chore: release v' || true)

# One section (### title) of the commits whose type matches the regex. Commits without a scope come first, together
# with scopes used only once ("- **Scope:** text"); a scope used two or more times becomes one bullet in bold with its
# commits as a nested list under it, in the order the scopes first appear.
section() { # title, type regex
  out=$(printf '%s\n' "$subjects" | sed -n -E "s/^($2)(\(([^)]*)\))?!?: (.+)\$/\3\t\4/p" | awk -F'\t' '
    function cap(x) { return toupper(substr(x, 1, 1)) substr(x, 2) }
    { scope[NR] = $1; text[NR] = $2; if ($1 != "") n[$1]++ }
    END {
      for (i = 1; i <= NR; i++) {
        if (scope[i] == "") print "- " text[i]
        else if (n[scope[i]] == 1) print "- **" cap(scope[i]) ":** " text[i]
      }
      for (i = 1; i <= NR; i++) {
        s = scope[i]
        if (s == "" || n[s] < 2 || done[s]) continue
        done[s] = 1
        print "- **" cap(s) "**"
        for (j = i; j <= NR; j++) if (scope[j] == s) print "  - " text[j]
      }
    }')
  [ -n "$out" ] && printf '### %s\n%s\n\n' "$1" "$out"
  return 0
}

# The file in DIST matching a pattern, or the pattern itself (with * as a wildcard) when there is no DIST.
file() {
  if [ -n "$DIST" ]; then
    for f in "$DIST"/$1; do [ -e "$f" ] && { basename "$f"; return; }; done
  fi
  printf '%s' "$1"
}

echo "Your own terminal cheatsheets: write topics in a tiny markup and get aligned, colored, paged output."
echo
suffix=${VER#"${VER%%-*}"}; suffix=${suffix#-}
[ -n "$suffix" ] && echo "> **Pre-release (\`$suffix\`).** Not finished yet: things may change between versions."
if [ $full = 0 ]; then
  [ -n "$suffix" ] && echo ">"
  echo "> **Nightly build.** Fresh from development, it may be rough around the edges. Full releases are the \`vX.Y.0\` ones."
fi
{ [ -n "$suffix" ] || [ $full = 0 ]; } && echo

cat <<EOF2
## Downloads

One static binary, no dependencies.

| System | File | Install |
|---|---|---|
| Windows | \`$(file "*-windows-x86_64.zip")\` | unzip, put \`xhelp.exe\` in a folder on your \`PATH\`; works in PowerShell and cmd |
| macOS (Apple silicon and Intel) | \`$(file "*-macos-universal.tar.gz")\` | unpack, \`sudo mv xhelp /usr/local/bin/\`; not signed: if macOS blocks it, \`xattr -d com.apple.quarantine /usr/local/bin/xhelp\` |
| Debian, Ubuntu | \`$(file "*_amd64.deb")\` / \`arm64.deb\` | \`sudo apt install ./xhelp_*.deb\` |
| Fedora, openSUSE | \`$(file "*.x86_64.rpm")\` / \`aarch64.rpm\` | \`sudo dnf install ./xhelp-*.rpm\` (openSUSE: \`sudo zypper install ./xhelp-*.rpm\`) |
| Arch Linux | \`$(file "*-x86_64.pkg.tar.zst")\` / \`aarch64\` | \`sudo pacman -U xhelp-*.pkg.tar.zst\` |
| any Linux | \`$(file "*-linux-x86_64.tar.gz")\` / \`linux-aarch64\` | unpack, copy \`xhelp\` to \`~/.local/bin\` or \`/usr/local/bin\` |

Checksums are in \`SHA256SUMS\`.

## What's new

EOF2
section "New" "feat"
section "Fixes" "fix"
section "Performance" "perf"
section "Documentation" "docs"
section "Build and packaging" "build|ci"
section "Maintenance" "chore|refactor|test|style"
other=$(printf '%s\n' "$subjects" | grep -vE '^(feat|fix|perf|docs|build|ci|chore|refactor|test|style)(\([^)]*\))?!?: ' | grep -v '^$' | sed 's/^/- /' || true)
[ -n "$other" ] && printf '### Other\n%s\n\n' "$other"
if [ -n "$PREV" ]; then
  echo "**Full changelog:** https://github.com/$REPO/compare/$PREV...$TAG"
else
  echo "First release."
fi
exit 0
