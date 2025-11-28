# Experiment of embedding nushell


```console
$ cargo run
   Compiling nushell-embed-stor-bug v0.1.0 (/home/user/prj/tmp/nushell-embed-stor-bug)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.91s
     Running `target/debug/nushell-embed-stor-bug`
Value(
    Custom {
        val: SQLiteDatabase {
            path: "file:memdb1?mode=memory&cache=shared",
            signals: Signals {
                signals: None,
            },
        },
        internal_span: Span {
            start: 133559,
            end: 133570,
        },
    },
    None,
)
Error: GenericError { error: "Failed to insert using the SQLite connection in memory from insert.rs.", msg: "no such table: log", span: Some(Span { start: 9223372036854775807, end: 9223372036854775807 }), help: None, inner: [] }
```
