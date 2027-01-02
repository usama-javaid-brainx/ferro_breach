const SIGNING_KEY = process.env.SIGNING_KEY;
if (!SIGNING_KEY) throw new Error("SIGNING_KEY is missing");

module.exports = { SIGNING_KEY };
