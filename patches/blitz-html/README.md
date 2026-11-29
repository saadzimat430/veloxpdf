# Downstream Blitz HTML patch

Source from the crates.io `blitz-html` 0.2.0 distribution at
[upstream revision `2984ad0`](https://github.com/DioxusLabs/blitz/commit/2984ad04f1cb5abc91ae77ed25be195ae143fa4f).
Original source retains its MIT or Apache 2.0 license. HTML5 recovery errors
no longer print to stdout, which can be the CLI's binary output stream.
