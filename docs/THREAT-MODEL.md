# Threat model

How could someone attack or misuse Ferrobreach, and what stops it? This page
grows with every milestone that adds a new danger.

| What could go wrong | What stops it today | What is left |
| --- | --- | --- |
| Someone scans a target without permission | Scope gate, no option to skip it, activity log | A person can write a false permission |
| A wide entry such as `*` allows too much | The gate accepts only exact names | None known |
| A typing mistake changes the permission | Unknown words in `scope.toml` are refused | A correct but wrong host name |
| An old permission is used again | The last day is checked every time | Someone can change the computer's clock |
| The tool overloads a server | Speed limit per host | Two copies at the same time |
| A secret leaks through the log | Values with secret names and passwords in web addresses are hidden. The folder and the file are private | Secrets with innocent names |
| Hidden codes in a name change your terminal | Control characters are removed before printing | None known |
| A name points to a new address in the middle of a scan | Each name is looked up once, and the whole scan uses that address | None known |
| A name points into a private network, or to the address that gives a cloud server its keys | The scan refuses private addresses, unless the same address is also in `scope.toml`. The key address (169.254.169.254) is always refused | Rare networks that hide a private address inside a public IPv6 one |
| A redirect sends the tool to another website | The gate is asked again before every request, also after a redirect. A test proves it | None known |
| A harmless link deletes or buys something | Only GET. Links with a `?` or words such as `delete` and `logout` stay closed | A site that changes things behind a link with an innocent name |
| Someone reads the saved results | The results file and every report can be opened only by your user. Secrets are never saved. `ferrobreach delete` removes the results of a target | Backups, and anyone who uses your account |
| A report lands in Git or is sent to the wrong person | Reports go to the private `.ferrobreach` folder, and the tool warns each time. An existing file is never replaced | A person who sends it anyway |
| A scanned site hides a script in its text to attack you through the report | All text is escaped. The page also allows only its own script, by its fingerprint (CSP), and loads nothing from the internet | A mistake in the browser |
| A scanned site hides a formula in the CSV file | Cells that begin with `=`, `+`, `-` or `@` get a `'` in front | Programs that ignore the `'` |
| A scanned site turns text around to fake an address | Signs that change the reading direction are removed in the terminal | Letters that only look the same |
| A problem looks repaired, but it is not | Only a fresh look at exactly the same place closes a problem. Errors, silence and a skipped check never do | A closed port counts as fixed, also when the server was only switched off |
| A fix breaks the site | Every card says what may break and how to undo it. Nothing is changed by the tool | A person who skips that part |
| A failed check looks like a good result | Every chosen check must leave a result. Errors, a firewall (403) and silence become "not checked" | A firewall that gives false pages instead of a 403 |
| "No problems" is understood as "safe" | Every scan ends with a sentence about its limits | People who do not read it |
| A scanned site sends a harmful or endless answer | Limits for size, time, redirects and requests. Scripts are read but never run. Control characters are removed before printing | A mistake in a library that reads HTML or certificates |
| The scan overloads a weak server | Five requests a second, at most 1500 in one scan, and a full stop when the server says "slow down" | A very small server |
| A found secret is shown or saved | The tool tells only what kind of secret and where. Contents of private files are never kept | None known |
| Someone else learns what you scan | No data goes to us or to a search service | Your DNS server sees the names that were looked up |
| The scan accepts a false certificate | It must, so that it can report it. So it never sends a password or cookie | App M6, where the tool logs in, must refuse bad certificates |
| A person writes that they own a target, but they don't | The scope file has an owner name and an end date | App M6 must ask for proof before active tests |
| The test browser opens a site without permission | No browser is used yet | App M6 must block every address that is not in the scope file, and use an empty profile |
| A recording from the browser holds passwords | No recordings are read yet | App M6 must remove cookies and passwords before it saves anything |
| A check file from a stranger is harmful | No check files are read yet | App M5 must never run programs from a check file, and must ask the scope gate for every address |
| A container image is built to trick the tool | The image is never started and never unpacked to your disk. Size, number of files and every list have a limit | A mistake in a library that reads archives |
| A code folder from a stranger starts a program through its Git settings | Only Git commands that read, with programs, hooks and downloads switched off. A test with a hostile project proves it | A new setting in a later version of Git |
| A link in a code folder leads to your private files | Links are never followed. Every path is checked again before it is opened | A file that changes in the same moment |
| Somebody learns from the download which packages you use | The whole list is downloaded and compared on your computer | The server sees which technologies you use, such as npm |
| The list of weaknesses is old, empty or broken, so everything looks fine | A list that its makers have not updated for 30 days, an empty one, or a saved one older than 7 days is refused. The packages become "not checked" | A mistake in the list itself |
| A found key lands in the results or in a public log | Only the kind of key, the file and the line are kept. Tests look for the key itself | The place shows others where to look. So replace the key first |
| The public log of the gate shows your old problems | It shows only what the change brings | A new problem is visible to everyone who can see the pull request |
| A pull request hides a problem from the gate | The gate also closes when something can't be checked any more, and when a key was only in a commit in the middle | Somebody who may change the workflow file can remove the gate. Ask for a second approval there |
| A file name in a pull request gives orders to GitHub through the log | Orders are switched off while the results are printed. Control characters are removed | None known |
| The GitHub key is stolen | No GitHub key is used yet | App M9 must accept a read-only key, and never save or print it |
| A library we use is attacked | `Cargo.lock` fixes every version, and `cargo audit` looks for known problems | A problem nobody knows yet |
