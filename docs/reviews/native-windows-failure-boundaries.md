# Native Windows failure boundaries

## Registry checkpoint

Implementation: `55e9db0`. Tests were written first and failed to compile against
the missing operation boundary; the private trait and shipping delegation then
made them pass. No public API or dependency changed.

Source review confirms the native wrapper still uses HKCU, opens existing keys
with the prior default read flags, creates keys with the prior defaults, and
reads/sets/deletes only the captured value. Native registry calls return their
original I/O results to the same read/write policy. Missing key/value remains
absence, other errors remain Storage, and decoding remains bounded and strict.
The create-subkey disposition is discarded as before. Backend serialization,
comparison and readback remain outside this extraction and unchanged.

Recording-operation tests assert exact key/value arguments, successful traces,
missing versus permission/I/O read errors, invalid stored types and failures at
create/set/delete. Each failure asserts the complete trace prefix, so later calls
and retries cannot silently occur. They invoke shipping read_with/write_with,
rather than testing an unrelated generic error conversion.

Both the new fault test and existing isolated real-registry round trip pass under
coverage instrumentation outside the sandbox. Formatting and strict all-target,
all-feature Clippy pass. Review found no additional registry findings at this
checkpoint. The complete change, native alert/metadata boundaries, full current
coverage gate and archive remain pending; no new whole-project coverage result
is claimed from these focused runs.
