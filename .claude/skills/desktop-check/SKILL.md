---
name: desktop-check
description: Check CLIQ on the user's real computer with the Skyrise tools (screenshots, mouse, keyboard) - the website or playground in their browser, the extension in VS Code, the prompt in a terminal. Use when seeing the real thing matters and a headless browser is not enough.
---

# Checking on the real desktop

Skyrise drives the user's own Linux desktop. Its tools end in `windows`, `look`, `elements`, `act`, `command`
and `draw`, and exist only in a session connected to that computer. If they are missing, say so in your report
and use headless Chromium with Playwright instead.

A headless browser is enough for layout, screenshots and tests. Use the desktop for what it cannot show: real
Firefox, a real graphics card, the installed extension, the terminal, two monitors.

There is **one** desktop and the user may be sitting at it. Only the member the lead gave it to uses it.

1. **Look first.** `windows` lists what is open and which window is active. A game, a call, or the user
   typing: stop, and report that the desktop is busy.
2. **Use your own window.** Open a new one. Leave the user's windows and tabs as they are.
3. **Before every click or key press, make sure your window is the active one.** Another window can take the
   focus at any moment, and then your keys land in it. Focus it in the same `act` list as the action, and
   after typing look at the result before going on. If the focus was lost, stop and see where the keys went.
4. Prefer `elements` and names over coordinates. Take a new `look` after anything moves.
5. **Look, don't act, on the user's accounts.** Their browser is signed in. Never merge, publish, post, buy,
   change a setting or type a password there.
6. **Leave it as you found it.** Close the windows you opened and the programs you started, nothing else.

Report what you saw, on which screen size and browser, with a screenshot of each problem.
