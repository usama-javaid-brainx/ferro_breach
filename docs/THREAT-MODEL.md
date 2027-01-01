# Threat model

How could someone attack or misuse Ferrobreach, and what stops it? This page
grows in M2, M4, M8, M10 and M11 of the terminal tool, and in every web
milestone.

| What could go wrong | What stops it in M1 | What is left |
| --- | --- | --- |
| Someone scans a target without permission | Scope gate, no option to skip it, activity log | A person can write a false permission |
| A wide entry such as `*` allows too much | The gate accepts only exact names | None known |
| A typing mistake changes the permission | Unknown words in `scope.toml` are refused | A correct but wrong host name |
| An old permission is used again | The last day is checked every time | Someone can change the computer's clock |
| The tool overloads a server | Speed limit per host | Two copies at the same time |
| A secret leaks through the log | Values with secret names are hidden, and the folder is private | Secrets with innocent names |
| Hidden codes in a name change your terminal | Control characters are removed before printing | None known |
| A name points to a new address after approval | Nothing yet | M2 must decide this before the first request |
| A redirect sends the tool to another website | Nothing yet, and no requests are sent in M1 | M2 must ask the scope gate again after each redirect |
| Someone reads the saved results | Results folder is private, and no secrets are saved | M3 must protect the results file and old reports |
| A failed check looks like a good result | No checks exist yet | M2 must show "not checked", never "passed" |
| A scanned site sends a harmful answer | No scans exist yet | M2 must limit size and time, and treat every answer as plain text |
| A person writes that they own a target, but they don't | The scope file has an owner name and an end date | M8 must ask for proof before active tests |
| A library we use is attacked | `Cargo.lock` fixes every version, and `cargo audit` looks for known problems | A problem nobody knows yet |
