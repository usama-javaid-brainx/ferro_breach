# Threat model

How could someone attack or misuse Ferrobreach, and what stops it? This page
grows in M6, M7, M8, M11 and M14.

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
| A library we use is attacked | `Cargo.lock` fixes every version, and `cargo audit` looks for known problems | A problem nobody knows yet |
