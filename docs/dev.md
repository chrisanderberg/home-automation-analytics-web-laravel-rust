# Local development

Run `./setup --parallel` in each Linux worktree, then `./dev`. Open the first
URL in the browser. The second belongs to Vite. Keep the terminal running
for live frontend updates. Restart after Rust or environment changes.
Ctrl+C stops this checkout's web server, queue worker and Vite together.

Each checkout uses an address in the IPv4 loopback range (127.0.0.0/8)
because browsers share cookies across ports. If you use a proxy, bypass
it for this range. Ports are remembered in `storage/app/dev.ports` and
reassigned when busy. If another process takes a port during startup,
the launcher retries with a new port for that server, up to three total
attempts. One launcher runs per checkout. Use separate
worktrees for concurrent instances, each with its own setup-generated
key and persistent development database. The launcher suppresses child
output to avoid retaining request logs. It has no LAN or trial mode.
