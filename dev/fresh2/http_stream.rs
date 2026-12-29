//! HTTP/1.1 server loop over an in-memory duplex stream: request parsing, chunked bodies, routing.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::io::{self, BufRead, BufReader, Cursor, Read, Write};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Method {
    Get,
    Head,
    Post,
    Delete,
}

impl std::str::FromStr for Method {
    type Err = Status;
    fn from_str(s: &str) -> Result<Self, Status> {
        match s {
            "GET" => Ok(Method::Get),
            "HEAD" => Ok(Method::Head),
            "POST" => Ok(Method::Post),
            "DELETE" => Ok(Method::Delete),
            _ => Err(Status::NOT_IMPLEMENTED),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Status(u16);

impl Status {
    const OK: Status = Status(200);
    const CREATED: Status = Status(201);
    const NO_CONTENT: Status = Status(204);
    const BAD_REQUEST: Status = Status(400);
    const NOT_FOUND: Status = Status(404);
    const NOT_ALLOWED: Status = Status(405);
    const TOO_LARGE: Status = Status(413);
    const NOT_IMPLEMENTED: Status = Status(501);

    fn reason(self) -> &'static str {
        static REASONS: OnceLock<HashMap<u16, &'static str>> = OnceLock::new();
        REASONS
            .get_or_init(|| {
                HashMap::from([
                    (200, "OK"),
                    (201, "Created"),
                    (204, "No Content"),
                    (400, "Bad Request"),
                    (404, "Not Found"),
                    (405, "Method Not Allowed"),
                    (413, "Content Too Large"),
                    (501, "Not Implemented"),
                ])
            })
            .get(&self.0)
            .copied()
            .unwrap_or("Unknown")
    }
}

#[derive(Default, Debug, Clone)]
struct Headers(Vec<(String, String)>);

impl Headers {
    fn get(&self, name: &str) -> Option<&str> {
        self.0.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    fn set(&mut self, name: &str, value: impl fmt::Display) -> &mut Self {
        self.0.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        self.0.push((name.to_string(), value.to_string()));
        self
    }
}

#[derive(Debug)]
enum HttpError {
    Closed,
    Io(io::Error),
    Bad(Status, &'static str),
}

impl From<io::Error> for HttpError {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::UnexpectedEof => HttpError::Bad(Status::BAD_REQUEST, "unexpected end of input"),
            _ => HttpError::Io(e),
        }
    }
}
impl From<Status> for HttpError {
    fn from(s: Status) -> Self {
        HttpError::Bad(s, s.reason())
    }
}

struct Request {
    method: Method,
    path: String,
    query: BTreeMap<String, String>,
    headers: Headers,
    body: Vec<u8>,
}

#[derive(Debug)]
struct Response {
    status: Status,
    headers: Headers,
    body: Vec<u8>,
}

impl Response {
    fn new(status: Status) -> Self {
        Response { status, headers: Headers::default(), body: vec![] }
    }
    fn text(status: Status, body: impl Into<String>) -> Self {
        let mut r = Response { body: body.into().into_bytes(), ..Response::new(status) };
        r.headers.set("Content-Type", "text/plain; charset=utf-8");
        r
    }
    fn write_to<W: Write + ?Sized>(&self, w: &mut W, head_only: bool) -> io::Result<()> {
        write!(w, "HTTP/1.1 {} {}\r\n", self.status.0, self.status.reason())?;
        for (n, v) in &self.headers.0 {
            write!(w, "{n}: {v}\r\n")?;
        }
        if self.status != Status::NO_CONTENT {
            write!(w, "Content-Length: {}\r\n", self.body.len())?;
        }
        w.write_all(b"\r\n")?;
        if !head_only {
            w.write_all(&self.body)?;
        }
        w.flush()
    }
}

/// Decodes a chunked body while reading.
struct Chunked<'a, R> {
    inner: &'a mut R,
    left: usize,
    done: bool,
}

impl<R: BufRead> Read for Chunked<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let invalid = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        if self.done || buf.is_empty() {
            return Ok(0);
        }
        if self.left == 0 {
            let line = read_line(self.inner)?.ok_or(io::ErrorKind::UnexpectedEof)?;
            let size = line.split(';').next().unwrap_or_default().trim();
            self.left = usize::from_str_radix(size, 16).map_err(|e| invalid(&format!("chunk size {size:?}: {e}")))?;
            if self.left == 0 {
                self.done = true;
                while read_line(self.inner)?.is_some_and(|l| !l.is_empty()) {}
                return Ok(0);
            }
        }
        let want = self.left.min(buf.len());
        let n = self.inner.read(&mut buf[..want])?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        self.left -= n;
        if self.left == 0 {
            let mut crlf = [0; 2];
            self.inner.read_exact(&mut crlf)?;
            if &crlf != b"\r\n" {
                return Err(invalid("chunk not terminated"));
            }
        }
        Ok(n)
    }
}

fn read_line<R: BufRead>(r: &mut R) -> io::Result<Option<String>> {
    let mut line = Vec::new();
    if r.read_until(b'\n', &mut line)? == 0 {
        return Ok(None);
    }
    while matches!(line.last(), Some(b'\r' | b'\n')) {
        line.pop();
    }
    Ok(Some(String::from_utf8_lossy(&line).into_owned()))
}

fn percent_decode(s: &str) -> Option<String> {
    let mut out = Vec::with_capacity(s.len());
    let mut bytes = s.bytes();
    while let Some(b) = bytes.next() {
        out.push(match b {
            b'%' => {
                let hi = (bytes.next()? as char).to_digit(16)?;
                let lo = (bytes.next()? as char).to_digit(16)?;
                (hi << 4 | lo) as u8
            }
            b'+' => b' ',
            b => b,
        });
    }
    String::from_utf8(out).ok()
}

const MAX_BODY: usize = 64;

fn read_request<R: BufRead>(r: &mut R) -> Result<Request, HttpError> {
    let bad = |m| HttpError::Bad(Status::BAD_REQUEST, m);
    let line = loop {
        match read_line(r)? {
            None => return Err(HttpError::Closed),
            Some(l) if l.is_empty() => continue,
            Some(l) => break l,
        }
    };
    let mut parts = line.splitn(3, ' ');
    let method = parts.next().unwrap().parse()?;
    let target = parts.next().ok_or(bad("no request target"))?;
    if !parts.next().is_some_and(|v| v.starts_with("HTTP/1.")) {
        return Err(bad("unknown protocol version"));
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let query = query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            Some((percent_decode(k)?, percent_decode(v)?))
        })
        .collect::<Option<BTreeMap<_, _>>>()
        .ok_or_else(|| bad("bad query encoding"))?;
    let path = percent_decode(path).ok_or_else(|| bad("bad path encoding"))?;

    let mut headers = Headers::default();
    loop {
        let line = read_line(r)?.ok_or(io::Error::from(io::ErrorKind::UnexpectedEof))?;
        if line.is_empty() {
            break;
        }
        let (n, v) = line.split_once(':').ok_or(bad("header without colon"))?;
        headers.0.push((n.to_string(), v.trim().to_string()));
    }
    let mut body = Vec::new();
    if headers.get("transfer-encoding").is_some_and(|v| v.eq_ignore_ascii_case("chunked")) {
        let mut chunked = Chunked { inner: r, left: 0, done: false };
        (&mut chunked).take(MAX_BODY as u64 + 1).read_to_end(&mut body)?;
        if body.len() > MAX_BODY {
            io::copy(&mut chunked, &mut io::sink())?;
            return Err(Status::TOO_LARGE.into());
        }
    } else if let Some(n) = headers.get("content-length") {
        let n: usize = n.parse().map_err(|_| bad("bad content length"))?;
        if n > MAX_BODY {
            io::copy(&mut r.take(n as u64), &mut io::sink())?;
            return Err(Status::TOO_LARGE.into());
        }
        body.resize(n, 0);
        r.read_exact(&mut body)?;
    }
    Ok(Request { method, path, query, headers, body })
}

type Handler = fn(&mut Store, &Request, &[&str]) -> Response;

#[derive(Default)]
struct Store {
    notes: BTreeMap<u32, String>,
    next: u32,
}

static ROUTES: &[(Method, &str, Handler)] = &[
    (Method::Get, "/", |_, _, _| Response::text(Status::OK, "it works\n")),
    (Method::Get, "/notes", list_notes),
    (Method::Post, "/notes", |store, req, _| match std::str::from_utf8(&req.body) {
        Ok(text) => {
            store.next += 1;
            store.notes.insert(store.next, text.to_owned());
            let mut r = Response::new(Status::CREATED);
            r.headers.set("Location", format_args!("/notes/{}", store.next));
            r
        }
        Err(e) => Response::text(Status::BAD_REQUEST, format!("{e}\n")),
    }),
    (Method::Get, "/notes/:id", |store, _, args| {
        match args[0].parse::<u32>().ok().and_then(|id| store.notes.get(&id)) {
            Some(t) => Response::text(Status::OK, t.as_str()),
            None => Response::text(Status::NOT_FOUND, "no such note\n"),
        }
    }),
    (Method::Delete, "/notes/:id", |store, _, args| {
        let gone = args[0].parse().ok().and_then(|id: u32| store.notes.remove(&id));
        Response::new(if gone.is_some() { Status::NO_CONTENT } else { Status::NOT_FOUND })
    }),
];

fn list_notes(store: &mut Store, req: &Request, _: &[&str]) -> Response {
    let needle = req.query.get("q").map(String::as_str).unwrap_or("");
    let limit = req.query.get("limit").and_then(|l| l.parse().ok()).unwrap_or(usize::MAX);
    let body: String = store
        .notes
        .iter()
        .filter(|(_, t)| t.contains(needle))
        .take(limit)
        .map(|(id, t)| format!("{id}: {}\n", t.escape_debug()))
        .collect();
    Response::text(Status::OK, body)
}

fn route(store: &mut Store, req: &Request) -> Response {
    let mut allowed = vec![];
    let segments: Vec<&str> = req.path.trim_matches('/').split('/').collect();
    for (method, pattern, handler) in ROUTES {
        let want: Vec<&str> = pattern.trim_matches('/').split('/').collect();
        if want.len() != segments.len() {
            continue;
        }
        let mut args = Vec::new();
        let fits = want.iter().zip(&segments).all(|(w, s)| {
            if w.starts_with(':') {
                args.push(*s);
                true
            } else {
                w == s
            }
        });
        if fits {
            if *method == req.method || (req.method == Method::Head && *method == Method::Get) {
                return handler(store, req, &args);
            }
            allowed.push(format!("{method:?}").to_uppercase());
        }
    }
    if allowed.is_empty() {
        Response::text(Status::NOT_FOUND, format!("nothing at {}\n", req.path))
    } else {
        let mut r = Response::new(Status::NOT_ALLOWED);
        r.headers.set("Allow", allowed.join(", "));
        r
    }
}

struct Duplex {
    input: Cursor<Vec<u8>>,
    output: Vec<u8>,
}
impl Read for Duplex {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.input.read(buf)
    }
}
impl Write for Duplex {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.output.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn serve<S: Read + Write>(store: &mut Store, stream: S) -> Result<(S, usize), HttpError> {
    let mut stream = BufReader::with_capacity(16, stream);
    let mut served = 0;
    loop {
        let (mut response, close, head) = match read_request(&mut stream) {
            Ok(req) => {
                let close = req.headers.get("Connection") == Some("close");
                (route(store, &req), close, req.method == Method::Head)
            }
            Err(HttpError::Closed) => break,
            Err(HttpError::Bad(status, why)) => (Response::text(status, format!("{why}\n")), status == Status::BAD_REQUEST, false),
            Err(e) => return Err(e),
        };
        if close {
            response.headers.set("connection", "close");
        }
        response.write_to(stream.get_mut(), head)?;
        served += 1;
        if close {
            break;
        }
    }
    Ok((stream.into_inner(), served))
}

fn main() {
    let sessions: &[&[u8]] = &[
        b"GET / HTTP/1.1\r\nHost: a\r\n\r\nHEAD / HTTP/1.1\r\n\r\nGET /missing%20page HTTP/1.1\r\n\r\n",
        b"POST /notes HTTP/1.1\r\nContent-Length: 11\r\n\r\nhello worldPOST /notes HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n6\r\nfirst \r\nB;ext=1\r\nand\tsecond\n\r\n0\r\nTrailer: x\r\n\r\nPOST /notes HTTP/1.1\r\ncontent-length: 9\r\n\r\ncr\xc3\xa8me br\xc3",
        b"POST /notes HTTP/1.1\r\ncontent-length: 5\r\n\r\ngr\xc3\xbcnGET /notes HTTP/1.1\r\n\r\nGET /notes?q=o&limit=1 HTTP/1.1\r\n\r\nGET /notes/2 HTTP/1.0\r\n\r\nDELETE /notes/2 HTTP/1.1\r\n\r\nDELETE /notes/2 HTTP/1.1\r\n\r\nPOST /notes/1 HTTP/1.1\r\nConnection: close\r\n\r\nGET /never HTTP/1.1\r\n\r\n",
        b"BREW /pot HTTP/1.1\r\n\r\n",
        b"GET /%zz HTTP/1.1\r\n\r\n",
        b"GET /\r\n\r\n",
        b"GET / HTTP/1.1\r\nbroken\r\n\r\n",
        b"POST /notes HTTP/1.1\r\nContent-Length: 50\r\n\r\ntoo short",
        b"POST /notes HTTP/1.1\r\nContent-Length: 70\r\n\r\n0123456789012345678901234567890123456789012345678901234567890123456789GET /notes?q=%67r HTTP/1.1\r\n\r\n",
        b"POST /notes HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\nxyz\r\n",
    ];
    let mut store = Store::default();
    let mut total = 0;
    for (i, input) in sessions.iter().enumerate() {
        println!("=== session {i}");
        match serve(&mut store, Duplex { input: Cursor::new(input.to_vec()), output: Vec::new() }) {
            Ok((d, n)) => {
                total += n;
                print!("{}", String::from_utf8_lossy(&d.output).replace("\r\n", "\n"));
                let left = d.input.get_ref().len() as u64 - d.input.position();
                println!("--- {n} responses, {left} bytes unread");
            }
            Err(HttpError::Io(e)) => println!("--- connection dropped: {:?}: {e}", e.kind()),
            Err(e) => println!("--- {e:?}"),
        }
    }
    println!("{total} requests, notes left: {:?}", store.notes);
}
