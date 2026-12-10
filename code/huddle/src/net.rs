//! Messages between the friends' processes: a few bytes over TCP, on this
//! machine only (127.0.0.1).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

/// What a message carries: a slip, or a total read out; from chapter 5,
/// also the dealer's pieces of a triple (a, b, c) and a friend's pieces
/// of the disguised numbers d and e, read out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Slip = 1,
    Total = 2,
    MaskA = 3,
    MaskB = 4,
    Product = 5,
    D = 6,
    E = 7,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Slip => "slip",
            Kind::Total => "total",
            Kind::MaskA => "a",
            Kind::MaskB => "b",
            Kind::Product => "c",
            Kind::D => "d",
            Kind::E => "e",
        }
    }
}

/// The sender number of the dealer, Malini (chapter 5): no friend has it.
pub const DEALER: u8 = 0xff;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message {
    pub kind: Kind,
    /// Who sent it: 0 is Ananya (A), 1 is Bhuvan (B), 2 is Chitra (C), ...
    pub from: u8,
    pub value: i64,
}

impl Message {
    /// The bytes on the wire: their count (4 bytes, always 10), then the
    /// kind (1 byte), the sender (1 byte) and the value (8 bytes), every
    /// number written biggest byte first.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = 10u32.to_be_bytes().to_vec();
        b.push(self.kind as u8);
        b.push(self.from);
        b.extend_from_slice(&self.value.to_be_bytes());
        b
    }

    /// Reads the 10 bytes after the count; says what was wrong, if anything.
    pub fn from_bytes(b: &[u8]) -> Result<Message, String> {
        if b.len() != 10 {
            return Err(format!("a message is 10 bytes, not {}", b.len()));
        }
        let kind = match b[0] {
            1 => Kind::Slip,
            2 => Kind::Total,
            3 => Kind::MaskA,
            4 => Kind::MaskB,
            5 => Kind::Product,
            6 => Kind::D,
            7 => Kind::E,
            k => return Err(format!("unknown message kind {k}")),
        };
        let value = i64::from_be_bytes(b[2..10].try_into().unwrap());
        Ok(Message {
            kind,
            from: b[1],
            value,
        })
    }
}

/// How long a friend waits for the others before giving up.
pub const PATIENCE: Duration = Duration::from_secs(10);

/// Sends one message to the friend listening on `port`, on a connection of
/// its own. The friend may not be listening yet (the processes start at
/// slightly different moments), so it tries again until PATIENCE runs out.
pub fn send(port: u16, msg: &Message) -> Result<(), String> {
    send_within(port, msg, PATIENCE)
}

/// `send`, giving up after `patience` (chapter 4: a friend whose laptop
/// has died is not waited for as long).
pub fn send_within(
    port: u16,
    msg: &Message,
    patience: Duration,
) -> Result<(), String> {
    let start = Instant::now();
    loop {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(mut s) => {
                return s
                    .write_all(&msg.to_bytes())
                    .map_err(|e| format!("sending to port {port}: {e}"));
            }
            Err(e) if start.elapsed() > patience => {
                return Err(format!("nobody answers on port {port}: {e}"));
            }
            Err(_) => thread::sleep(Duration::from_millis(20)),
        }
    }
}

/// Waits for the next message on the listener (one per connection).
pub fn receive(listener: &TcpListener) -> Result<Message, String> {
    receive_within(listener, PATIENCE)
}

/// `receive`, giving up after `patience`.
pub fn receive_within(
    listener: &TcpListener,
    patience: Duration,
) -> Result<Message, String> {
    let start = Instant::now();
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut s = loop {
        match listener.accept() {
            Ok((s, _)) => break s,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if start.elapsed() > patience {
                    return Err(format!(
                        "waited {} s for a message",
                        patience.as_secs()
                    ));
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(e) => return Err(e.to_string()),
        }
    };
    s.set_nonblocking(false).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(PATIENCE))
        .map_err(|e| e.to_string())?;
    let mut len = [0u8; 4];
    s.read_exact(&mut len).map_err(|e| e.to_string())?;
    let len = u32::from_be_bytes(len);
    if len != 10 {
        return Err(format!("a message says it is {len} bytes; ours are 10"));
    }
    let mut body = [0u8; 10];
    s.read_exact(&mut body).map_err(|e| e.to_string())?;
    Message::from_bytes(&body)
}

/// A standing connection between two friends (chapter 6). Oblivious
/// transfer sends long messages back and forth, hundreds of bytes for a
/// number on RFC 7919's clock and a megabyte of grid columns for OT
/// extension, so the two keep one connection open for the whole evening
/// instead of one connection per message.
pub struct Link {
    stream: TcpStream,
    /// With `--log`, one line per message: what it carries and its size.
    pub log: bool,
    /// Bytes sent and received so far, counted for the book.
    pub sent: u64,
    pub received: u64,
}

/// The largest message a link accepts: 64 MiB, so that a wrong length
/// gives an error instead of an attempt to read gigabytes.
pub const LINK_MAX: u32 = 64 << 20;

impl Link {
    /// Waits for the other friend to connect to `port` (Ananya's side).
    pub fn accept(port: u16) -> Result<Link, String> {
        let listener = TcpListener::bind(("127.0.0.1", port))
            .map_err(|e| format!("listening on port {port}: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let start = Instant::now();
        let stream = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if start.elapsed() > PATIENCE {
                        return Err(format!("nobody came to port {port}"));
                    }
                    thread::sleep(Duration::from_millis(5));
                }
                Err(e) => return Err(e.to_string()),
            }
        };
        Link::over(stream)
    }

    /// Connects to the friend listening on `port` (Bhuvan's side), trying
    /// again until PATIENCE runs out, as `send` does.
    pub fn connect(port: u16) -> Result<Link, String> {
        let start = Instant::now();
        loop {
            match TcpStream::connect(("127.0.0.1", port)) {
                Ok(s) => return Link::over(s),
                Err(e) if start.elapsed() > PATIENCE => {
                    return Err(format!("nobody answers on port {port}: {e}"));
                }
                Err(_) => thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    /// A link over a connection already made (chapter 7: friends who
    /// take several calls on one port).
    pub fn over(stream: TcpStream) -> Result<Link, String> {
        stream.set_nonblocking(false).map_err(|e| e.to_string())?;
        // Base OTs on RFC 7919's clock take seconds: wait up to a minute.
        stream
            .set_read_timeout(Some(Duration::from_secs(60)))
            .map_err(|e| e.to_string())?;
        stream.set_nodelay(true).map_err(|e| e.to_string())?;
        Ok(Link {
            stream,
            log: false,
            sent: 0,
            received: 0,
        })
    }

    /// One message: its length (4 bytes), a one-byte tag that says what
    /// it carries, then the bytes.
    pub fn send(
        &mut self,
        tag: u8,
        what: &str,
        body: &[u8],
    ) -> Result<(), String> {
        let mut b = ((body.len() + 1) as u32).to_be_bytes().to_vec();
        b.push(tag);
        b.extend_from_slice(body);
        self.stream
            .write_all(&b)
            .map_err(|e| format!("sending {what}: {e}"))?;
        self.sent += b.len() as u64;
        if self.log {
            println!("  sent        {what}: {} bytes", b.len());
        }
        Ok(())
    }

    /// The next message, whatever its tag (chapter 12: a server learns
    /// who called, a phone or the other server, from the first message).
    pub fn receive_any(&mut self, what: &str) -> Result<(u8, Vec<u8>), String> {
        let mut len = [0u8; 4];
        self.stream
            .read_exact(&mut len)
            .map_err(|e| format!("waiting for {what}: {e}"))?;
        let len = u32::from_be_bytes(len);
        if len == 0 || len > LINK_MAX {
            return Err(format!("{what}: a message of {len} bytes"));
        }
        let mut b = vec![0u8; len as usize];
        self.stream
            .read_exact(&mut b)
            .map_err(|e| format!("reading {what}: {e}"))?;
        self.received += 4 + len as u64;
        if self.log {
            println!("  received    {what}: {} bytes", 4 + len);
        }
        let tag = b.remove(0);
        Ok((tag, b))
    }

    /// The next message, which must carry `tag`.
    pub fn receive(&mut self, tag: u8, what: &str) -> Result<Vec<u8>, String> {
        let mut len = [0u8; 4];
        self.stream
            .read_exact(&mut len)
            .map_err(|e| format!("waiting for {what}: {e}"))?;
        let len = u32::from_be_bytes(len);
        if len == 0 || len > LINK_MAX {
            return Err(format!("{what}: a message of {len} bytes"));
        }
        let mut b = vec![0u8; len as usize];
        self.stream
            .read_exact(&mut b)
            .map_err(|e| format!("reading {what}: {e}"))?;
        if b[0] != tag {
            return Err(format!(
                "expected {what} (tag {tag}), got tag {}",
                b[0]
            ));
        }
        self.received += 4 + len as u64;
        if self.log {
            println!("  received    {what}: {} bytes", 4 + len);
        }
        b.remove(0);
        Ok(b)
    }
}

/// The bytes of a message in hexadecimal, for `--log`.
pub fn hex(bytes: &[u8]) -> String {
    let h: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
    h.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_round_trips() {
        let m = Message {
            kind: Kind::Slip,
            from: 0,
            value: -112,
        };
        let b = m.to_bytes();
        assert_eq!(b.len(), 14);
        assert_eq!(hex(&b), "00 00 00 0a 01 00 ff ff ff ff ff ff ff 90");
        assert_eq!(Message::from_bytes(&b[4..]), Ok(m));
    }

    #[test]
    fn bad_bytes_are_an_error_not_a_crash() {
        assert!(Message::from_bytes(&[1, 0]).is_err());
        assert!(Message::from_bytes(&[9; 10]).is_err());
    }
}
