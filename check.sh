#!/bin/sh
set -eu
test -s presets.txt
grep -q . presets.txt
# qm2s-7ca6
