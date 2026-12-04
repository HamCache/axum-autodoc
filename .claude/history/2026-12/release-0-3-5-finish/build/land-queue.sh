#!/usr/bin/env bash
# Land one piece, waiting up to 2 h for a land in progress; log to land-{piece}.log.
B=/home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build
T=/home/user/Claude-AI/plugins/hamcache/skills/autopilot/scripts
cd /home/user/axum-autodoc || exit 1
p=$1
TEAM_GIT_LOCK_WAIT_SEC=7200 node $T/team-git.mjs land --slug release-0-3-5-finish --piece "$p" --checks $B/checks.json --build $B --message-file $B/msg-$p.txt > $B/land-$p.log 2>&1
echo "exit $?" >> $B/land-$p.log
grep -E "merged|suite|landed|undone|failed|exit|refus" $B/land-$p.log
