#!/bin/bash
# Draws preview.png from card.html (needs Chrome, or CHROME=...)
cd "$(dirname "$0")" && "${CHROME:-google-chrome}" --headless --no-sandbox --hide-scrollbars --allow-file-access-from-files --window-size=1280,640 --screenshot="$PWD/preview.png" "file://$PWD/card.html" 2>/dev/null
