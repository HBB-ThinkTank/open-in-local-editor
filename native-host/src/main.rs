//! Windows Native Messaging host for Open in Local Editor.
#![forbid(unsafe_code)]

mod paths;
mod protocol;

#[cfg(windows)]
mod windows;

use std::io;

fn main() -> io::Result<()> {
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
        windows::handle(request.operation)
    }
    #[cfg(not(windows))]
    {
        let _ = request.operation;
        protocol::Response::error("unsupported_platform")
    }
}
