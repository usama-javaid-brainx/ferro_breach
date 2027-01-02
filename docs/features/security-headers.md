# Security headers and CORS

**What it does.** It finds missing protection in the answers of your site, and
rules that let any website read the data of your visitors.

**Everyday example.** Headers are notes for the browser, such as "do not show
this page inside another website". CORS is the guest list for other websites.

**How it works inside.** `crates/web/src/pages.rs` reads the headers of the home
page. It judges a Content-Security-Policy like a browser does, so
`'unsafe-inline'` next to a nonce is no problem. For CORS it asks as if it was
`https://stranger.invalid`. It is a problem only if that stranger is allowed
together with cookies.

**How to use it.** `ferrobreach scan NAME --only headers`

**What it can't do.** Headers are read only on the home page. Other pages can
have other headers.
