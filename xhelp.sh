#!/usr/bin/env bash
# xhelp - personal quick cheatsheets in the terminal
# usage: xhelp <topic>      (xhelp with no topic lists them)
#        xhelp -test       fake long story for testing the pager
# add a topic: write a function named topic_<name> and add a line to TOPICS

TOPICS=(
  "git|Git: setup, daily flow, commit prefixes"
  "vpn|VPN: WireGuard (school) + Tailscale usage"
  "xfce|XFCE: workspaces, window tiling, launchers, screenshots"
)

# colors only on a tty
if [ -t 1 ]; then
  B=$'\e[1m'; D=$'\e[2m'; R=$'\e[0m'
  C=$'\e[36m'; G=$'\e[32m'; Y=$'\e[33m'; M=$'\e[35m'
else
  B=""; D=""; R=""; C=""; G=""; Y=""; M=""
fi

title() { printf '\f\n%s%s== %s ==%s\n' "$B" "$C" "$1" "$R"; }
# row <command> <description>
row() { printf '  %s%-46s%s %s%s%s\n' "$G" "$1" "$R" "$D" "$2" "$R"; }
note() { printf '  %s%s%s\n' "$D" "$1" "$R"; }

topic_git() {
  title "SETUP (once)"
  row 'git config --global user.name "Name"'      'your commit name'
  row 'git config --global user.email "a@b.c"'    'your commit email'
  row 'git config --global init.defaultBranch main' 'new repos start on main'
  row 'git config --global pull.rebase false'     'pull = merge (or true = rebase)'
  row 'git config --global --list'                'show config'
  row 'ssh-keygen -t ed25519 -C "a@b.c"'          'make key, add ~/.ssh/*.pub to GitHub'
  row 'ssh -T git@github.com'                     'test the key'

  title "START"
  row 'git init'                                  'new repo here'
  row 'git clone <url> [dir]'                     'copy remote repo'
  row 'git remote add origin <url>'               'link local repo to remote'
  row 'git remote -v'                             'show remotes'
  row 'git remote set-url origin <url>'           'change remote URL (e.g. https -> ssh)'
  row 'git ls-remote [origin]'                    'list remote refs = test the URL/auth works'

  title "DAILY FLOW"
  row 'git status -sb'                            'short status + branch'
  row 'git diff'                                  'unstaged changes'
  row 'git add <file> | git add -A'               'stage file | everything'
  row 'git add -p'                                'stage piece by piece (approve hunks)'
  row 'git diff --staged'                         'review what will be committed'
  row 'git commit -m "feat: msg"'                 'commit staged'
  row 'git commit --amend'                        'fix last commit (unpushed only!)'
  row 'git pull'                                  'fetch + merge remote changes'
  row 'git push'                                  'send commits'
  row 'git push -u origin main'                   'first push, remember upstream'

  title "BRANCHES"
  row 'git switch -c <name>'                      'create + switch'
  row 'git switch <name>'                         'switch'
  row 'git branch'                                'list (-d <name> delete)'
  row 'git merge <name>'                          'merge into current branch'

  title "LOOK / UNDO"
  row 'git log --oneline --graph -15'             'compact history'
  row 'git restore <file>'                        'discard unstaged changes'
  row 'git restore --staged <file>'               'unstage'
  row 'git stash | git stash pop'                 'park changes | bring back'
  row 'git reset --soft HEAD~1'                   'undo last commit, keep changes'
  row 'git revert <hash>'                         'safe undo via new commit'

  title "IGNORE LOCALLY (not shared, not in .gitignore)"
  row 'echo ".claude/" >> .git/info/exclude'      'per-clone ignore, same syntax as .gitignore'
  row 'git config --global core.excludesFile ~/.gitignore_global' 'same, for ALL repos'
  note 'only for untracked files: an already tracked file needs git rm --cached first'
  row 'git status --ignored'                      'show what is ignored'
  row 'git check-ignore -v <path>'                'which rule ignores it'

  title "COMMIT PREFIXES  <type>(scope): message"
  row 'feat:'     'new feature'
  row 'fix:'      'bug fix'
  row 'docs:'     'documentation only'
  row 'style:'    'formatting, no code change'
  row 'refactor:' 'restructure, no feature/fix'
  row 'perf:'     'performance improvement'
  row 'test:'     'add/fix tests'
  row 'build:'    'build system, dependencies'
  row 'ci:'       'CI config'
  row 'chore:'    'maintenance, misc (no src change)'
  row 'revert:'   'revert an earlier commit'
  note 'scope optional: feat(auth): add login | breaking change: feat!: ... '
  note 'rules: imperative, lowercase, no period, <= 72 chars'
  echo
}

topic_vpn() {
  title "WIREGUARD  (school: 172.22.0.6/32, routes only 172.21.0.0/24)"
  row 'cd ".../ManagementPocitacovychSieti/wireguard"' 'run from the folder with school.conf'
  row 'sudo wg-quick up ./school.conf'            'connect (keep the ./)'
  row 'sudo wg show'                              'status: look for "latest handshake"'
  row 'sudo wg-quick down ./school.conf'          'disconnect'
  row 'ping -c 3 172.21.0.4'                      'verify tunnel (Proxmox host)'
  row 'https://172.21.0.4:8006/'                  'Proxmox UI; accept self-signed cert'
  note 'Windows: WireGuard app > Import tunnel from file > school.conf > Activate'

  title "WIREGUARD FIXES"
  row 'does not exist / looks in /etc/wireguard'  'use ./school.conf or the full path'
  row 'Permission denied'                         'use sudo'
  row 'interface school already exists'           'wg-quick down ./school.conf first'
  row 'up but no handshake'                       'UDP 193.87.59.117:48222 blocked, or old keys'
  row 'ping ok, browser times out'                'use https + :8006; no other VPN on 172.21.0.0/24'
  row 'world accessible warning'                  'harmless on NTFS/exFAT drive'
  row 'RTNETLINK ... not supported'               'kernel module missing: wireguard-dkms + headers'
  note 'school.conf holds your private key: never commit/share it'

  title "TAILSCALE: CONNECT"
  row 'sudo tailscale up'                         'connect / log in (prints auth URL)'
  row 'sudo tailscale down'                       'disconnect'
  row 'tailscale status'                          'devices, IPs, online state'
  row 'tailscale ip -4'                           'this machine tailnet IP'
  row 'tailscale ping <host>'                     'test path (direct vs relay)'
  row 'tailscale netcheck'                        'network / DERP relay diagnostics'
  row 'sudo tailscale logout'                     'remove this device from the account'

  title "TAILSCALE: REACH DEVICES"
  row 'ssh user@<host>'                           'by MagicDNS name or 100.x.y.z IP'
  row 'tailscale ssh <host>'                      'SSH via Tailscale auth (no keys)'
  row 'tailscale file cp <file> <host>:'          'send file (Taildrop)'
  row 'tailscale file get <dir>'                  'receive waiting files'
  row 'tailscale set --hostname <name>'           'rename this device'

  title "TAILSCALE: SHARE / EXPOSE"
  row 'tailscale serve <port>'                    'share local service inside tailnet'
  row 'tailscale funnel <port>'                   'expose to public internet (careful)'
  row 'tailscale serve status | serve reset'      'show | clear serve config'

  title "TAILSCALE: EXIT NODE / SUBNET"
  row 'sudo tailscale up --advertise-exit-node'   'offer this machine as exit node'
  row 'sudo tailscale up --exit-node=<host>'      'route all traffic via that node'
  row 'sudo tailscale up --exit-node='            'stop using exit node'
  row 'sudo tailscale up --advertise-routes=10.0.0.0/24' 'share a subnet (approve in admin console)'
  row 'sudo tailscale up --accept-routes'         'use subnets others advertise'
  note 'exit node / routes need approval at login.tailscale.com/admin/machines'
  note 'both VPNs at once: fine unless routes overlap with 172.21.0.0/24'
  echo
}

topic_xfce() {
  title "WORKSPACES"
  row 'Ctrl+Alt+Arrows'            'switch workspace'
  row 'Ctrl+Alt+Shift+Arrows'      'move window to workspace in that direction'
  row 'Ctrl+Alt+Home | End'        'move window to previous | next workspace'
  row 'Ctrl+Alt+1..9,0'            'go to workspace 1..10'
  row 'Ctrl+Super+1..9,0'          'move window to workspace 1..10'
  row 'Alt+Insert | Alt+Delete'    'add | delete workspace'
  row 'Ctrl+Alt+D'                 'show desktop'

  title "WINDOW ALIGNMENT / TILING"
  row 'Super+Left | Right'         'tile to left | right half'
  row 'Ctrl+Super+Up | Down'       'tile to top | bottom half'
  row 'Super+Up'                   'maximize'
  row 'Super+Down'                 'hide (minimize)'
  row 'Alt+F11'                    'fullscreen'
  row 'Alt+F12'                    'always on top'
  row 'Alt+F6'                     'stick (show on all workspaces)'
  row 'Alt+F7 | Alt+F8'            'move | resize with keyboard'
  row 'Alt+Shift+PgUp | PgDn'      'raise | lower window'
  row 'Alt+Space'                  'window menu'
  row 'Alt+F4'                     'close window'

  title "SWITCHING / LAUNCHERS"
  row 'Alt+Tab | Alt+Shift+Tab'    'cycle windows forward | back'
  row 'Super+Tab'                  'switch window'
  row 'Ctrl+Alt+T'                 'terminal'
  row 'Ctrl+Shift+Alt+T'           'root terminal (pkexec)'
  row 'Super+E'                    'file manager (Thunar)'
  row 'Super+L | Ctrl+Alt+L'       'lock screen'
  row 'Alt+F1 | Super | Ctrl+Esc'  'whisker menu'
  row 'Alt+F2 | Alt+F3'            'app finder'
  row 'Ctrl+Shift+Esc'             'task manager'
  row 'Ctrl+Alt+Esc'               'xkill (click a window to kill)'
  row 'Super+P'                    'display settings'

  title "SCREENSHOTS"
  row 'Print | Shift+Print | Alt+Print'            'full | region | window'
  row 'Ctrl+Print | Ctrl+Shift+Print | Ctrl+Alt+Print' 'same, to clipboard'
  row 'Shift+Super+S'              'region to clipboard'
  echo
}

# fake content to try out paging (xhelp -test)
topic_test() {
  title "CHAPTER 1: THE EGG WAKES UP"
  note "Once upon a time, in a cold fridge door, lived a small brown egg named Edo."
  note "Every night he heard the milk carton snore and the butter whisper about faraway places."
  note "\"I am more than breakfast,\" said Edo, \"I want to see the world.\""
  note "The old pickle jar only laughed and rolled its lid."
  note "But Edo had made up his mind, and an egg with a plan is hard to crack."

  title "CHAPTER 2: THE ESCAPE"
  note "At dawn the door opened and a warm hand reached in for the juice."
  note "Edo took a deep breath, rolled to the edge and hopped into a grocery bag."
  note "Inside there was bread, one lemon and a very grumpy cabbage."
  note "\"Where are you going?\" asked the cabbage. \"Everywhere,\" said Edo."
  note "The cabbage said nothing, but he looked a little jealous."

  title "CHAPTER 3: THE BUS"
  note "The bag rode a bus that smelled of rain and old coins."
  note "Edo pressed against the window and watched the town slide past."
  note "A pigeon on the roof waved a wing, so he waved back with his shell."
  note "At the third stop a boy sat on the bag, and Edo held his breath."
  note "Luckily the bread was soft and caught the weight."

  title "CHAPTER 4: THE PICNIC"
  note "In the park the bag was set down on a checkered blanket."
  note "An ant named Mira marched over and offered to be his guide."
  note "She showed him the pond, the big oak and a hill built for rolling."
  note "\"Careful,\" said Mira, \"you are round, and hills are not kind to the round.\""
  note "Edo smiled. \"That is exactly why I came.\""

  title "CHAPTER 5: THE HILL"
  note "He climbed to the top with the help of two beetles and a dandelion."
  note "The wind tasted like grass and summer, and the whole city looked tiny."
  note "Edo counted to three, closed his eyes and rolled."
  note "Faster and faster he went, past the bench, past the dog, past a very surprised duck."
  note "He did not crack once. Eggs are tougher than they look."

  title "CHAPTER 6: THE POND"
  note "At the bottom of the hill was a pond, round and shiny like a spoon."
  note "A leaf drifted by and Edo hopped on, because a trip needs a boat."
  note "A frog named Bruno agreed to be captain for one fly, paid in advance."
  note "They sailed to the lily island and watched the fish write circles in the water."
  note "It was the quietest, best hour of Edo's life."

  title "CHAPTER 7: THE STORM"
  note "Clouds gathered, thunder rumbled, and the pond turned the colour of a slate."
  note "Bruno hopped to shore, and the leaf spun like a plate on a stick."
  note "Edo held on to the stem with both his thoughts and all his courage."
  note "A big drop landed right on his head, and he said \"ouch\" very politely."
  note "Then, as quickly as it came, the storm was gone and a rainbow stood over the hill."

  title "CHAPTER 8: THE WAY HOME"
  note "Mira and the beetles carried him back to the blanket on a bit of bark."
  note "The boy was still there, looking for his lost egg. He had been crying a little."
  note "Edo rolled up to his shoe and gave a tiny knock."
  note "The boy laughed, put him gently into the bag and walked home."
  note "In the fridge door, Edo told the pickle jar everything, and the jar finally stopped laughing."

  title "THE END"
  note "Moral: even an egg can go far, if he is brave enough to roll."
  note "(If you read this on the last page, paging forward works. Now go back with <- or a.)"
  echo
}

list_topics() {
  title "xhelp topics"
  local t
  for t in "${TOPICS[@]}"; do
    printf '  %s%-10s%s %s%s%s\n' "$G" "${t%%|*}" "$R" "$D" "${t#*|}" "$R"
  done
  printf '\n  usage: %sxhelp <topic>%s\n\n' "$B" "$R"
}

# Print the output page by page when it is taller than the terminal.
# Sections (marked with \f by title) are never split across pages if they fit.
# Keys: -> / d / space / n = next, <- / a / p / b = previous, q = quit
show() {
  local out
  out=$("$@")
  if [ ! -t 1 ] || [ ! -t 0 ]; then
    printf '%s\n' "$out" | tr -d '\f'
    return
  fi

  local h avail sec n cur curn
  local -a secs pages
  h=$(tput lines 2>/dev/null || echo 24)
  avail=$((h - 1))   # last row is the footer

  IFS=$'\f' read -r -d '' -a secs <<< "$out"
  cur=""; curn=0
  for sec in "${secs[@]}"; do
    [ -z "${sec//[$' \t\n']/}" ] && continue
    n=$(printf '%s\n' "$sec" | wc -l)
    if [ "$curn" -gt 0 ] && [ $((curn + n)) -gt "$avail" ]; then
      pages+=("$cur"); cur=""; curn=0
    fi
    if [ "$curn" -eq 0 ]; then sec="${sec#$'\n'}"; n=$(printf '%s\n' "$sec" | wc -l); fi
    cur+="$sec"$'\n'; curn=$((curn + n))
  done
  [ "$curn" -gt 0 ] && pages+=("$cur")

  if [ "${#pages[@]}" -le 1 ]; then
    printf '%s\n' "$out" | tr -d '\f'
    return
  fi

  local i=0 total=${#pages[@]} key rest
  tput smcup 2>/dev/null; tput civis 2>/dev/null
  trap 'tput cnorm 2>/dev/null; tput rmcup 2>/dev/null' RETURN
  while true; do
    tput clear 2>/dev/null
    printf '%s' "${pages[$i]}"
    tput cup $((h - 1)) 0 2>/dev/null
    printf '%s page %d/%d   <-/a prev   ->/d next   q quit%s' "$D" $((i + 1)) "$total" "$R"
    IFS= read -rsn1 key || break
    if [ "$key" = $'\e' ]; then
      read -rsn2 -t 0.05 rest
      case "$rest" in
        '[C'|'[B') key=d;;
        '[D'|'[A') key=a;;
        '') key=q;;
        *) key="";;
      esac
    fi
    case "$key" in
      d|D|n|N|' '|'') [ "$i" -lt $((total - 1)) ] && i=$((i + 1));;
      a|A|p|P|b|B)    [ "$i" -gt 0 ] && i=$((i - 1));;
      q|Q)            break;;
    esac
  done
}

main() {
  local name="${1:-}" t
  case "$name" in
    ""|-h|--help|list) show list_topics; exit 0;;
    -test) show topic_test; exit 0;;
  esac
  for t in "${TOPICS[@]}"; do
    if [ "${t%%|*}" = "$name" ]; then
      show "topic_$name"
      exit 0
    fi
  done
  echo "Unknown topic: $name" >&2
  list_topics >&2
  exit 1
}

main "$@"
