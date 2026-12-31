This policy covers the ShoHerd app, the shoherd command, and this website.

- ShoHerd has no accounts and no server. Your conversations, and everything else it reads from your agents, are not sent to the developer.
- The app does not collect usage data.
- This website counts visits. It does this without cookies and without identifying you.

## The app

### What it reads

To show you what your agents are doing, ShoHerd reads the following on your computer. It uses this only to show it to you in the app and in the output of the shoherd command, and to answer agents you have added it to.

- The records, settings, and instruction files kept by the tools it supports, such as Claude Code, Codex, Antigravity, and Grok Build. The records include your conversations.
- Running processes, with their CPU and memory use
- On macOS, which hosts your agents connect to and how much data they send and receive
- The location and size of folders your agents created

### What it stores

ShoHerd stores its settings, the icons and sounds you make, and a log of your agents’ network connections on your computer. The log has the host, the process that connected, the time, and the amount of data. ShoHerd removes entries older than the period you chose for the session list, which is 24 hours unless you change it.

These files are in `~/Library/Application Support/app.product.shoherd` on macOS and `~/.config/shoherd` on Linux. To remove them, delete that folder.

### When it connects to the internet

| When | Where | What is sent |
| --- | --- | --- |
| Looking up the names of the hosts your agents connect to | Your DNS server | IP addresses and candidate host names |
| Checking for a new version at launch and every hour, and downloading it when you choose to update | GitHub | A request for the file. As with any connection, GitHub can see your IP address. You can turn off the automatic check in Settings. |
| Making an icon or a sound | The tool you choose: Claude Code, Codex, or Antigravity | The description you type, and the current draft when you change an icon. The privacy policy of that tool’s provider applies. |
| Logging in to or out of a tool from Settings | The tool’s own command connects to its service | What that command sends |

### What it gives to agents (MCP)

If you add ShoHerd to an agent such as Claude Code or Codex as an MCP server, that agent can use ShoHerd to look up your running sessions, conversations, agent memory, traffic records, and storage. This includes conversations from other projects and other tools. If you do not add it, ShoHerd gives nothing to any agent.

What an agent reads may be sent to the company that provides it, and that company’s privacy policy applies. If you turn off “Share conversation contents” in Settings > MCP, agents get only details such as titles, folders, and sizes.

To give an agent a conversation or similar content, ShoHerd writes it to a file on your computer. The file is deleted when the agent disconnects.

## This website

### Visits

This website runs on Cloudflare, which receives your IP address in order to send you the pages. To learn how many people visit and from where, it uses Cloudflare Web Analytics. This records the page, the site you came from, your country, browser, operating system, and type of device, and how fast the page loaded. According to [Cloudflare](https://www.cloudflare.com/web-analytics/), it does not use cookies or local storage, and does not identify visitors by their IP address or browser information.

### Cookies and ads

This website does not set cookies and has no ads.

### Downloads

The app is downloaded from GitHub. The [GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) applies to the download.

## Changes to this policy

If this policy changes, the new version is posted on this page with its date.
