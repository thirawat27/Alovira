//! The little of HTTP that an agent on the same computer needs: one request for each connection.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// A request without what is of no interest here.
#[derive(Clone, Debug, Default)]
pub(super) struct Request {
    pub method: String,
    pub path: String,
    /// Names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

/// What goes back.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Reply {
    pub status: u16,
    /// JSON, or nothing.
    pub body: String,
}

impl Reply {
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Self { status, body: body.into() }
    }

    fn write(&self, to: &mut impl Write) -> io::Result<()> {
        let word = match self.status {
            200 => "OK",
            202 => "Accepted",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            411 => "Length Required",
            413 => "Content Too Large",
            415 => "Unsupported Media Type",
            _ => "Service Unavailable",
        };
        let more = match self.status {
            401 => "WWW-Authenticate: Bearer\r\n",
            405 => "Allow: POST\r\n",
            _ => "",
        };
        let kind = if self.body.is_empty() { "" } else { "Content-Type: application/json\r\n" };
        let (status, length) = (self.status, self.body.len());
        write!(
            to,
            "HTTP/1.1 {status} {word}\r\n{kind}{more}Content-Length: {length}\r\n\
             Cache-Control: no-store\r\nConnection: close\r\n\r\n{}",
            self.body
        )?;
        to.flush()
    }
}

/// How much a request may be. Agents write little.
const HEAD: u64 = 16 << 10;
const BODY: usize = 1 << 20;
/// How many requests may be answered at once.
const MOST: usize = 16;
/// How long a request may take to arrive, and its answer to leave.
const PATIENCE: Duration = Duration::from_secs(10);

/// Reads a request, or tells what is wrong with it. `None` when there is none.
fn read(stream: &mut (impl Read + Write)) -> io::Result<Option<Result<Request, Reply>>> {
    let bad = |status| Ok(Some(Err(Reply::new(status, ""))));
    let mut from = BufReader::new(stream);
    let mut head = from.by_ref().take(HEAD);
    let mut line = String::new();
    head.read_line(&mut line)?;
    if line.is_empty() {
        return Ok(None);
    }
    let mut words = line.split_whitespace();
    let (Some(method), Some(path), Some(version)) = (words.next(), words.next(), words.next())
    else {
        return bad(400);
    };
    if !version.starts_with("HTTP/1.") {
        return bad(400);
    }
    let mut request = Request { method: method.into(), path: path.into(), ..Request::default() };
    loop {
        line.clear();
        head.read_line(&mut line)?;
        if !line.ends_with('\n') {
            return bad(if head.limit() == 0 { 413 } else { 400 });
        }
        let text = line.trim_end();
        if text.is_empty() {
            break;
        }
        let Some((name, value)) = text.split_once(':') else { return bad(400) };
        let name = name.to_ascii_lowercase();
        // Two of them, or a space in the name, may mean something else to another reader.
        if name.contains(char::is_whitespace) || request.header(&name).is_some() {
            return bad(400);
        }
        request.headers.push((name, value.trim().into()));
    }
    if request.header("transfer-encoding").is_some() {
        return bad(411);
    }
    let length = match request.header("content-length").map(str::parse::<usize>) {
        None => 0,
        Some(Ok(n)) if n <= BODY => n,
        Some(Ok(_)) => return bad(413),
        Some(Err(_)) => return bad(400),
    };
    if request.header("expect").is_some_and(|e| e.eq_ignore_ascii_case("100-continue")) {
        from.get_mut().write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
    }
    let mut body = vec![0; length];
    from.read_exact(&mut body)?;
    let Ok(body) = String::from_utf8(body) else { return bad(400) };
    request.body = body;
    Ok(Some(Ok(request)))
}

/// Whether the name of a host, with or without a port, is this computer.
fn is_here(host: &str) -> bool {
    let name = match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    };
    ["127.0.0.1", "localhost", "[::1]"].iter().any(|h| name.eq_ignore_ascii_case(h))
}

/// Turns away what a page in a browser may send. Such a page can reach this computer under a name of
/// its own, which the header `Host` then has.
pub(super) fn is_welcome(r: &Request) -> bool {
    let origin = r.header("origin").is_none_or(|o| {
        let host = o.strip_prefix("http://").or(o.strip_prefix("https://"));
        host.is_some_and(is_here)
    });
    origin && r.header("host").is_some_and(is_here)
}

/// A request on its way. It has to be here in time as a whole, or those who send a letter now and then
/// would keep all places.
struct Arriving<'a> {
    stream: &'a TcpStream,
    until: Instant,
}

impl Read for Arriving<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.stream.set_read_timeout(Some(left))?;
        self.stream.read(buf)
    }
}

impl Write for Arriving<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// Answers one connection.
fn serve(mut stream: TcpStream, answer: &impl Fn(&Request) -> Reply) -> io::Result<()> {
    stream.set_write_timeout(Some(PATIENCE))?;
    let mut arriving = Arriving { stream: &stream, until: Instant::now() + PATIENCE };
    let Some(request) = read(&mut arriving)? else { return Ok(()) };
    match request {
        Ok(r) => answer(&r).write(&mut stream),
        Err(refused) => refuse(&stream, &refused, PATIENCE),
    }
}

/// Answers a request that was not read to its end, and lets the rest of it come for a while. The system
/// would tear the connection down otherwise, and the answer with it.
fn refuse(mut stream: &TcpStream, reply: &Reply, patience: Duration) -> io::Result<()> {
    reply.write(&mut stream)?;
    stream.shutdown(Shutdown::Write)?;
    let mut rest = Arriving { stream, until: Instant::now() + patience };
    io::copy(&mut rest, &mut io::sink()).map(|_| ())
}

/// Takes requests from this computer on its own threads until the program ends. Returns the port,
/// which the system chooses when it was 0.
pub(super) fn listen(
    port: u16,
    answer: impl Fn(&Request) -> Reply + Send + Sync + 'static,
) -> io::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    let port = listener.local_addr()?.port();
    let (answer, open) = (Arc::new(answer), Arc::new(AtomicUsize::new(0)));
    let accept = move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else {
                // The system may be out of files for a moment.
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            if !stream.peer_addr().as_ref().map(SocketAddr::ip).is_ok_and(|ip| ip.is_loopback()) {
                continue;
            }
            if open.load(Ordering::Acquire) >= MOST {
                // Others wait behind it, so it does not get long.
                _ = refuse(&stream, &Reply::new(503, ""), Duration::from_millis(20));
                continue;
            }
            open.fetch_add(1, Ordering::AcqRel);
            let (answer, count) = (answer.clone(), Busy(open.clone()));
            let serve = move || {
                let _count = count;
                // An agent that went away gets no answer.
                _ = serve(stream, &*answer);
            };
            _ = std::thread::Builder::new().name("alovira mcp".into()).spawn(serve);
        }
    };
    std::thread::Builder::new().name("alovira mcp".into()).spawn(accept)?;
    Ok(port)
}

/// Counts a connection until it ends, however that happens.
struct Busy(Arc<AtomicUsize>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn request(text: &str) -> Result<Request, u16> {
        // What is written back lies behind what is read, where nobody looks.
        let mut both = Cursor::new(text.as_bytes().to_vec());
        let r = read(&mut both).map_err(|_| 0_u16)?.ok_or(1_u16)?;
        r.map_err(|r| r.status)
    }

    #[test]
    fn a_request_that_comes_letter_by_letter_ends_in_time() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("there is a free port");
        let port = listener.local_addr().expect("it listens").port();
        let mut slow = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("it listens");
        let (stream, _) = listener.accept().expect("somebody came");
        let sends = std::thread::spawn(move || {
            while slow.write_all(b"a").is_ok() {
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        let begin = Instant::now();
        let until = begin + Duration::from_millis(200);
        let end = read(&mut Arriving { stream: &stream, until });
        assert!(end.is_err() && begin.elapsed() < Duration::from_secs(5), "{:?}", begin.elapsed());
        drop(stream);
        sends.join().expect("it ends as well");
    }

    #[test]
    fn what_is_refused_is_told_also_while_the_rest_still_comes() {
        let port = listen(0, |_| Reply::new(200, "")).expect("there is a free port");
        let mut lost = 0;
        for size in [BODY + 1, 8 * BODY] {
            let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("it listens");
            let head =
                format!("POST /mcp HTTP/1.1\r\nHost: localhost\r\nContent-Length: {size}\r\n\r\n");
            let sent = s.write_all(head.as_bytes()).and_then(|()| s.write_all(&vec![b'a'; size]));
            let mut answer = String::new();
            let read = sent.and_then(|()| s.read_to_string(&mut answer));
            lost += u32::from(read.is_err() || !answer.starts_with("HTTP/1.1 413 "));
        }
        assert_eq!(lost, 0);
    }

    #[test]
    fn a_request_is_read() {
        let text = "POST /mcp HTTP/1.1\r\nHost: localhost:7\r\nContent-Length: 4\r\nX-A:  b \r\n\r\n{\"\"}more";
        let r = request(text).expect("it is sound");
        assert_eq!(
            (r.method.as_str(), r.path.as_str(), r.body.as_str()),
            ("POST", "/mcp", "{\"\"}")
        );
        assert_eq!((r.header("x-a"), r.header("host")), (Some("b"), Some("localhost:7")));
    }

    #[test]
    fn what_is_broken_or_too_large_is_refused() {
        let post = |more: &str| request(&format!("POST / HTTP/1.1\r\n{more}")).err();
        assert_eq!(request("").err(), Some(1));
        assert_eq!(request("hello\r\n\r\n").err(), Some(400));
        assert_eq!(request("GET / HTTP/2\r\n\r\n").err(), Some(400));
        assert_eq!(post("a: b\r\n"), Some(400), "it ends too early");
        assert_eq!(post("a\r\n\r\n"), Some(400));
        assert_eq!(post("a : b\r\n\r\n"), Some(400));
        assert_eq!(post("Host: a\r\nhost: b\r\n\r\n"), Some(400));
        assert_eq!(post(&format!("a: {}\r\n\r\n", "b".repeat(20_000))), Some(413));
        assert_eq!(post("Content-Length: 9999999\r\n\r\n"), Some(413));
        assert_eq!(post("Content-Length: -1\r\n\r\n"), Some(400));
        assert_eq!(post("Transfer-Encoding: chunked\r\n\r\n"), Some(411));
        assert_eq!(post("Content-Length: 5\r\n\r\nabc"), Some(0), "the rest never came");
        let mut bytes = Cursor::new(b"POST / HTTP/1.1\r\nContent-Length: 1\r\n\r\n\xFF".to_vec());
        assert!(matches!(read(&mut bytes), Ok(Some(Err(r))) if r.status == 400));
    }

    #[test]
    fn only_this_computer_is_welcome() {
        let from = |host: &str, origin: Option<&str>| {
            let mut r = Request::default();
            r.headers.push(("host".into(), host.into()));
            r.headers.extend(origin.map(|o| ("origin".into(), o.into())));
            is_welcome(&r)
        };
        for host in ["127.0.0.1:7777", "localhost", "LocalHost:1", "[::1]:80"] {
            assert!(from(host, None), "{host}");
        }
        for host in
            ["evil.example:7777", "127.0.0.1.evil.example", "localhost:x", "", "192.168.1.2"]
        {
            assert!(!from(host, None), "{host}");
        }
        assert!(from("localhost:7", Some("http://localhost:3000")));
        for origin in ["https://evil.example", "null", "http://localhost.evil.example", "file://"] {
            assert!(!from("localhost:7", Some(origin)), "{origin}");
        }
        assert!(!is_welcome(&Request::default()), "HTTP 1.1 always names the host");
    }
}
