# Align BISECT RPLAN document ownership with GRAPH

On BISECT base 7fd4e51c, the RPLAN core contract owns the document,
metadata and provenance types. The I/O crate re-exports the same types
so existing imports and parser signatures continue to work. The moved
definitions match the GRAPH document module byte for byte. Reporting
and district aggregation still use the RPLAN parsers.

Locked offline tests passed with 412 tests across core, I/O, audit,
district aggregation and reporting. One documentation example was ignored.
