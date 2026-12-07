use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    if serving()
        && let Err(error) = app::https::start()
    {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }

    app::configure().run()
}

/// Whether the command line starts the web server: no command, or `serve`.
fn serving() -> bool {
    std::env::args().nth(1).is_none_or(|command| command == "serve")
}
