//! Bounded, length-prefixed UTF-8 JSON messages.

use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};

const MAX_MESSAGE: usize = 64 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u32,
    pub operation: Operation,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Operation {
    // An empty struct variant rejects unexpected fields, unlike a unit variant.
    Ping {},
    Open { url: String },
    Configure {},
}

#[derive(Debug, Serialize)]
pub struct Response {
    version: u32,
    ok: bool,
    code: &'static str,
}

impl Response {
    pub fn success(code: &'static str) -> Self {
        // Report acceptance, not a guarantee that an editor displayed the file.
        Self { version: 1, ok: true, code }
    }

    pub fn error(code: &'static str) -> Self {
        // Do not disclose private local paths or raw operating-system errors.
        Self { version: 1, ok: false, code }
    }
}

fn read_frame(input: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    // Distinguish clean EOF from a truncated header.
    let mut header = [0u8; 4];
    loop {
        match input.read(&mut header[..1]) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    input.read_exact(&mut header[1..])?;

    // Reject invalid sizes before allocating memory.
    let length = u32::from_ne_bytes(header) as usize;
    if length == 0 || length > MAX_MESSAGE {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid message length"));
    }
    let mut body = vec![0; length];
    input.read_exact(&mut body)?;
    Ok(Some(body))
}

fn write_frame(output: &mut impl Write, response: &Response) -> io::Result<()> {
    // Native Messaging uses a native-endian 32-bit byte count.
    let bytes = serde_json::to_vec(response).map_err(io::Error::other)?;
    output.write_all(&(bytes.len() as u32).to_ne_bytes())?;
    output.write_all(&bytes)?;
    output.flush()
}

pub fn serve(
    input: &mut impl Read,
    output: &mut impl Write,
    mut handler: impl FnMut(Request) -> Response,
) -> io::Result<()> {
    // A malformed frame terminates the connection; malformed JSON gets an error.
    while let Some(body) = read_frame(input)? {
        let response = match serde_json::from_slice::<Request>(&body) {
            Ok(request) => handler(request),
            Err(_) => Response::error("invalid_request"),
        };
        write_frame(output, &response)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn frame(body: &[u8]) -> Vec<u8> {
        // Encode a request exactly as a browser would.
        let mut bytes = (body.len() as u32).to_ne_bytes().to_vec();
        bytes.extend_from_slice(body);
        bytes
    }

    #[test]
    fn rejects_unknown_fields_and_operations() {
        // Neither the request nor its nested operation may carry extra commands.
        for body in [
            r#"{"version":1,"operation":{"type":"ping"},"editor":"cmd.exe"}"#,
            r#"{"version":1,"operation":{"type":"ping","args":[]}}"#,
            r#"{"version":1,"operation":{"type":"ping","url":"file:///C:/a.html"}}"#,
            r#"{"version":1,"operation":{"type":"ping","type":"open"}}"#,
            r#"{"version":1,"operation":{"type":"execute"}}"#,
            r#"{"version":1,"operation":{"type":"configure","path":"C:/another.exe"}}"#,
            r#"{"version":1,"operation":{"type":"configure","args":[]}}"#,
            r#"{"version":1,"operation":{"type":"configure","url":"file:///C:/a.html"}}"#,
            r#"{"version":1,"operation":{"type":"configure","editor":"another.exe"}}"#,
            r#"{"version":1,"operation":{"type":"open","url":"file:///C:/a.html","args":[]}}"#,
        ] {
            assert!(serde_json::from_str::<Request>(body).is_err(), "{body}");
        }
    }

    #[test]
    fn accepts_parameterless_configurator_request() {
        // A settings request may select neither an executable nor any arguments.
        let request: Request = serde_json::from_str(
            r#"{"version":1,"operation":{"type":"configure"}}"#
        ).unwrap();
        assert_eq!(request.version, 1);
        assert!(matches!(request.operation, Operation::Configure {}));
    }

    #[test]
    fn rejects_invalid_lengths_and_truncation() {
        // Invalid lengths and incomplete frames must never reach the handler.
        for bytes in [
            0u32.to_ne_bytes().to_vec(),
            ((MAX_MESSAGE + 1) as u32).to_ne_bytes().to_vec(),
            vec![1, 0],
            vec![5, 0, 0, 0, b'x'],
        ] {
            assert!(read_frame(&mut Cursor::new(bytes)).is_err());
        }
    }

    #[test]
    fn handles_valid_and_invalid_json_frames() {
        // A bad JSON request must not execute a handler or corrupt the next frame.
        let mut bytes = frame(b"not JSON");
        bytes.extend(frame(br#"{"version":1,"operation":{"type":"ping"}}"#));
        let mut output = Vec::new();
        let mut calls = 0;
        serve(&mut Cursor::new(bytes), &mut output, |_| {
            calls += 1;
            Response::success("pong")
        }).unwrap();
        assert_eq!(calls, 1);
        let mut reader = Cursor::new(output);
        let first: serde_json::Value = serde_json::from_slice(&read_frame(&mut reader).unwrap().unwrap()).unwrap();
        let second: serde_json::Value = serde_json::from_slice(&read_frame(&mut reader).unwrap().unwrap()).unwrap();
        assert_eq!(first["code"], "invalid_request");
        assert_eq!(second["code"], "pong");
        assert!(read_frame(&mut reader).unwrap().is_none());
    }
}
