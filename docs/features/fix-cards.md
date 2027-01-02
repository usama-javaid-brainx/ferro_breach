# Fix cards

**What it does.** Every check has a card: why it matters, the exact fix for your
technology, what may break, how to undo it, and how to check it yourself.

**Everyday example.** A recipe that also says what to do if you burn it.

**How it works inside.** The cards are the text files in `checks/`. A test
refuses a card that is not complete. Another test copies the Nginx lines of nine
cards into a server in front of the weak app, scans again, and expects that all
nine problems are gone.

**How to use it.** `ferrobreach fix FB-012`, or only for one technology:
`ferrobreach fix FB-012 --for rails`.

**What it can't do.** It changes nothing by itself. We ran the Nginx, Redis and
Apache examples. The lines for Rails, Laravel, Django, Express and Next.js
follow the official guides, but we have not run them inside a real app yet. That
comes with App M5.
