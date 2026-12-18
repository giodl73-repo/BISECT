# RPLAN and RCTX string codecs

On BISECT base 993e52eb, move the string codecs and their error type to
the RPLAN contract. The codecs validate the schema, convert legacy
documents and verify context hashes. They carry no filesystem I/O.
The old rplan-io imports re-export the same functions and types.

BISECT reporting and RCOUNT district aggregation call the contract
directly. BICK confirms their production rplan-io edges are gone.
District examples still exercise the old writer through a development
dependency. Locked offline validation passed 412 tests with one ignored.
