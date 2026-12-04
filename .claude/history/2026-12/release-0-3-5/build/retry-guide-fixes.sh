cd /home/user/axum-autodoc
until grep -q '^exit' /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/land-release-notes.log 2>/dev/null; do sleep 20; done
node /home/user/Claude-AI/plugins/hamcache/skills/autopilot/scripts/team-git.mjs discard --slug release-0-3-5 --piece guide-fixes > /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/retry-guide-fixes.log 2>&1
node /home/user/Claude-AI/plugins/hamcache/skills/autopilot/scripts/team-git.mjs piece --slug release-0-3-5 --piece guide-fixes --try 2 >> /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/retry-guide-fixes.log 2>&1
W=.claude/worktrees/team-release-0-3-5-guide-fixes
git -C $W log --oneline -1 >> /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/retry-guide-fixes.log 2>&1
git -C $W revert --no-commit 4113ca0 >> /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/retry-guide-fixes.log 2>&1 && git -C $W status --short | wc -l >> /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/retry-guide-fixes.log
echo "piece-ready" >> /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/retry-guide-fixes.log
until node /home/user/Claude-AI/plugins/hamcache/skills/autopilot/scripts/team-git.mjs land --slug release-0-3-5 --piece rustdoc --checks /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/checks.json --build /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build --message-file /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/msg-rustdoc.txt > /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/land-rustdoc.log 2>&1; do grep -q "lock" /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/land-rustdoc.log || break; sleep 20; done
echo "exit $?" >> /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/land-rustdoc.log
