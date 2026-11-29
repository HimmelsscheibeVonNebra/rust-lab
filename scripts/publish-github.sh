#!/usr/bin/env bash
# Creates the GitHub repository and pushes this directory to it.
#
#   scripts/publish-github.sh [owner/name] [private|public]
#   (default: HimmelsscheibeVonNebra/rust-lab, private)
#
# Needs git and the GitHub CLI, logged in:  gh auth login
# GitHub Pages on a free account needs a public repository; make it public
# here ("public") or later in Settings.
set -euo pipefail
cd "$(dirname "$0")/.."
REPO=${1:-HimmelsscheibeVonNebra/rust-lab}
VIS=${2:-private}
case "$VIS" in private|public) ;; *) echo "visibility must be private or public"; exit 1 ;; esac

if [ ! -d .git ]; then
	git init -q -b main
	git add -A
	git commit -q -m "Rust Lab 0.2.0: browser VM (rustc/cargo 1.97.1, weeks 1-7) and Docker setup for the PC labs"
	echo "committed $(git ls-files | wc -l) files"
fi
gh repo create "$REPO" "--$VIS" --source . --remote origin --push \
	--description "Rust in the browser: a v86 Linux VM with rustc and cargo, for a 16-week course"
echo "pushed: https://github.com/$REPO"
if [ "$VIS" = public ]; then
	gh api -X POST "repos/$REPO/pages" -f "source[branch]=main" -f "source[path]=/" > /dev/null 2>&1 \
		&& echo "GitHub Pages enabled: https://${REPO%%/*}.github.io/${REPO##*/}/ (ready in a few minutes)" \
		|| echo "enable Pages in Settings -> Pages -> Deploy from a branch -> main / (root)"
fi
