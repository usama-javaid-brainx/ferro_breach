# Verify

**What it does.** It looks at one problem again and shows before and after.

**Everyday example.** After the plumber leaves, you open the tap once more.

**How it works inside.** The tool runs the same check at the same place, through
the same scope gate. Only a clear answer about exactly this place closes a
problem. An error, a firewall or silence gives "not checked", and the problem
stays open. A normal scan does the same with every open problem, also when no
page links to it any more.

**How to use it.** `ferrobreach verify FB-012`. The exit code is 0 if it is
fixed, and 1 if not, so scripts can use it.

**What it can't do.** A closed port counts as fixed. If you only switched the
server off, the problem comes back with it.
