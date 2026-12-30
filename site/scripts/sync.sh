#!/bin/sh
# Refreshes the files this site serves from their real sources. Run after a new Cherry release or docs build.
set -eu
cd "$(dirname "$0")/.."
cherry="${CHERRY_DIR:-$HOME/Documents/Projects/Cherry}"
docs="${CHERRY_DOCS_DIR:-$HOME/Downloads/CherryDocs}"
mkdir -p static/downloads static/docs static/img static/play
cp "$cherry/dist/Cherry-1.7.user.js" "$cherry/dist/Cherry-1.7-gpnext.zip" static/downloads/
rsync -a --delete "$docs/out/" static/docs/
cp "$docs/dist/guide-loader.webp" static/img/
# The live menu on the page: the real Cherry on the stand-in game from its own test page.
cp ../src-tauri/resources/cherry.js static/play/cherry.js
cp "$cherry/preview/mock.js" "$cherry/preview/fixtures/projectiles.js" static/play/
