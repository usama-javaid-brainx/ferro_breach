# Threat model

How could someone attack or misuse Ferrobreach, and what stops it? This page
grows with every milestone that adds a new danger.

| What could go wrong | What stops it in App M1 | What is left |
| --- | --- | --- |
| Someone scans a target without permission | Scope gate, no option to skip it, activity log | A person can write a false permission |
| A wide entry such as `*` allows too much | The gate accepts only exact names | None known |
| A typing mistake changes the permission | Unknown words in `scope.toml` are refused | A correct but wrong host name |
| An old permission is used again | The last day is checked every time | Someone can change the computer's clock |
| The tool overloads a server | Speed limit per host | Two copies at the same time |
| A secret leaks through the log | Values with secret names and passwords in web addresses are hidden. The folder and the file are private | Secrets with innocent names |
| Hidden codes in a name change your terminal | Control characters are removed before printing | None known |
| A name points to a new address after approval | Nothing yet | App M2 must decide this before the first request |
| A redirect sends the tool to another website | Nothing yet, and no requests are sent in App M1 | App M2 must ask the scope gate again after each redirect |
| Someone reads the saved results | Results folder is private, and no secrets are saved | App M3 must protect the results file and old reports |
| A failed check looks like a good result | No checks exist yet | App M2 must show "not checked", never "passed" |
| A scanned site sends a harmful answer | No scans exist yet | App M2 must limit size and time, and treat every answer as plain text |
| A person writes that they own a target, but they don't | The scope file has an owner name and an end date | App M6 must ask for proof before active tests |
| The test browser opens a site without permission | No browser is used yet | App M6 must block every address that is not in the scope file, and use an empty profile |
| A recording from the browser holds passwords | No recordings are read yet | App M6 must remove cookies and passwords before it saves anything |
| A check file from a stranger is harmful | No check files are read yet | App M5 must never run programs from a check file, and must ask the scope gate for every address |
| A container image is built to trick the tool | No images are read yet | App M4 must limit size and never write files from an image outside its own folder |
| The GitHub key is stolen | No GitHub key is used yet | App M9 must accept a read-only key, and never save or print it |
| A library we use is attacked | `Cargo.lock` fixes every version, and `cargo audit` looks for known problems | A problem nobody knows yet |
