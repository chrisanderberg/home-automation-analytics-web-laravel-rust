# 02: Isolated development servers and automatic port allocation

**What to build:** Launch two development instances without port, session or worker conflicts.

Blocked by: 01

Status: claimed

- [ ] Allocate distinct application and Vite ports, display usable URLs and verify asset refresh in each instance.
- [ ] Reuse available assignments after restart and recover from occupied ports and simultaneous launches.
- [ ] Isolate cookies, keys, databases, logs, assets and queue workers. Stop one instance without interrupting another.
- [ ] Bind to loopback by default and verify that starting development never exposes a trial.

## Comments
Claimed by workflow/02 at bac876d.
