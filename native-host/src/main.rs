//! Native Messaging host for Open in Local Editor.
#![forbid(unsafe_code)]

mod paths;
mod protocol;
mod registration;
mod cli;

#[cfg(any(windows, test))]
mod config;
mod platform;
#[cfg(windows)]
mod launcher;

use std::io;

fn main() -> io::Result<()> {
    // Administrative commands are selected only by explicit local CLI arguments.
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Some(result) = cli::run(&args) {
        return result;
    }

    // Reserve standard output exclusively for framed protocol responses.
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    protocol::serve(&mut input, &mut output, handle)
}

fn handle(request: protocol::Request) -> protocol::Response {
    // Reject unsupported protocol versions before processing any operation.
    if request.version != 1 {
        return protocol::Response::error("unsupported_version");
    }
    #[cfg(windows)]
    {
        launcher::handle(request.operation)
    }
    #[cfg(not(windows))]
    {
        let _ = request.operation;
        protocol::Response::error("unsupported_platform")
    }
}
