//! The Model Context Protocol, as far as a program with a few tools needs it.
//!
//! Since the version of 2026 every request stands for itself. The versions before begin with
//! `initialize`, and agents still use them. See <https://modelcontextprotocol.io/specification>.

use alovira_core::Id;

use super::http::{Reply, Request, is_welcome};
use super::json::{Value, quote, read};
use super::png::{base64, png};
use super::visit::{Answer, Sight, Target, Wish, key, place};
use alovira_core::input::Key;
use alovira_core::vec2;

/// The newest version.
const NEW: &str = "2026-07-28";
/// Those that begin with `initialize`, the newest first.
const OLD: [&str; 2] = ["2025-11-25", "2025-06-18"];

/// How many lines are typed at once.
const MOST_LINES: usize = 200;

const TOOLS: &str = include_str!("tools.json");

const HELP: &str = "This is a program with a window that is being developed. Call look to see what is in the \
    window, use it like a person would, and check with screenshot how it looks. Places are in points from \
    the top left of the window.";

/// What answers the agents.
pub(super) struct Server<F> {
    /// Name of the program.
    pub title: String,
    pub token: Option<String>,
    /// Hands a wish to a window and waits for the answer.
    pub ask: F,
}

/// What went wrong with a request: the status of HTTP, the number and the words of JSON-RPC.
struct Wrong(u16, i32, String, Option<String>);

impl Wrong {
    fn new(status: u16, code: i32, text: impl Into<String>) -> Self {
        Self(status, code, text.into(), None)
    }

    fn version(asked: &str) -> Self {
        let all: Vec<_> = std::iter::once(NEW).chain(OLD).map(quote).collect();
        let data = format!(r#"{{"supported":[{}],"requested":{}}}"#, all.join(","), quote(asked));
        Self(400, -32022, "Unsupported protocol version".into(), Some(data))
    }

    fn reply(self, id: &str) -> Reply {
        let Self(status, code, text, data) = self;
        let data = data.map(|d| format!(r#","data":{d}"#)).unwrap_or_default();
        let error = format!(r#"{{"code":{code},"message":{}{data}}}"#, quote(&text));
        Reply::new(status, format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{error}}}"#))
    }
}

/// Whether two texts are the same, in a time that does not tell where they differ.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |all, (a, b)| all | (a ^ b)) == 0
}

impl<F: Fn(String, Wish) -> Answer> Server<F> {
    /// Answers a request.
    pub fn answer(&self, r: &Request) -> Reply {
        if !is_welcome(r) {
            return Reply::new(403, "");
        }
        let given = r.header("authorization").and_then(|a| a.split_once(' '));
        let given =
            given.filter(|(kind, _)| kind.eq_ignore_ascii_case("bearer")).map(|g| g.1.trim());
        if self.token.as_deref().is_some_and(|t| !given.is_some_and(|g| same(g, t))) {
            return Reply::new(401, "");
        }
        if r.path != "/mcp" {
            return Reply::new(404, "");
        }
        if r.method != "POST" {
            return Reply::new(405, "");
        }
        // A page in a browser cannot send this without asking first, which is not answered.
        let kind = r.header("content-type").and_then(|k| k.split(';').next());
        if !kind.is_some_and(|k| k.trim().eq_ignore_ascii_case("application/json")) {
            return Reply::new(415, "");
        }
        let Some(message) = read(&r.body) else {
            return Wrong::new(400, -32700, "Parse error").reply("null");
        };
        let method = message.get("method").and_then(Value::text);
        let sound = message.get("jsonrpc").and_then(Value::text) == Some("2.0");
        let (Some(method), true) = (method, sound) else {
            return Wrong::new(400, -32600, "Invalid request").reply("null");
        };
        let id = match message.get("id") {
            // Nothing that is told without a question matters here.
            None => return Reply::new(202, ""),
            Some(Value::Text(t)) => quote(t),
            Some(Value::Number(n)) => n.clone(),
            Some(_) => return Wrong::new(400, -32600, "Invalid request").reply("null"),
        };
        let params = message.get("params").unwrap_or(&Value::Null);
        match self.result(r, method, params) {
            Ok(result) => {
                Reply::new(200, format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{{result}}}}}"#))
            }
            Err(wrong) => wrong.reply(&id),
        }
    }

    /// The members of the result.
    fn result(&self, r: &Request, method: &str, params: &Value) -> Result<String, Wrong> {
        let meta = params.get("_meta");
        let meta = |name: &str| meta?.get(&format!("io.modelcontextprotocol/{name}"));
        let version = meta("protocolVersion").and_then(Value::text);
        let header = r.header("mcp-protocol-version");
        let Some(version) = version else {
            // An agent of an older version, which tells it once and then in a header.
            return match header {
                _ if method == "initialize" => Ok(self.initialize(params)),
                Some(NEW) => Err(Wrong::new(400, -32602, "The version is missing in _meta")),
                Some(h) if !OLD.contains(&h) => Err(Wrong::version(h)),
                _ if method == "ping" => Ok(String::new()),
                _ => self.tools(method, params).unwrap_or_else(|| {
                    Err(Wrong::new(200, -32601, format!("Method not found: {method}")))
                }),
            };
        };
        if version != NEW {
            return Err(Wrong::version(version));
        }
        let name = params.get("name").and_then(Value::text).filter(|_| method == "tools/call");
        let headers = [
            ("mcp-protocol-version", Some(version)),
            ("mcp-method", Some(method)),
            ("mcp-name", name),
        ];
        for (header, value) in headers {
            if value.is_some() && r.header(header) != value {
                let text = format!("Header mismatch: {header} differs from the body or is missing");
                return Err(Wrong::new(400, -32020, text));
            }
        }
        if !matches!(meta("clientCapabilities"), Some(Value::Object(_))) {
            return Err(Wrong::new(400, -32602, "The capabilities are missing in _meta"));
        }
        // The tools stay the same as long as the program runs, and it may be another one after that.
        let cached = r#""ttlMs":0,"cacheScope":"private""#;
        let result = if method == "server/discover" {
            let all: Vec<_> = std::iter::once(NEW).chain(OLD).map(quote).collect();
            let (all, help) = (all.join(","), quote(HELP));
            format!(
                r#""supportedVersions":[{all}],"capabilities":{{"tools":{{}}}},"instructions":{help},{cached},"_meta":{{"io.modelcontextprotocol/serverInfo":{}}}"#,
                self.info()
            )
        } else {
            let no = || Err(Wrong::new(404, -32601, format!("Method not found: {method}")));
            let result = self.tools(method, params).unwrap_or_else(no)?;
            if method == "tools/list" { format!("{result},{cached}") } else { result }
        };
        Ok(format!(r#""resultType":"complete",{result}"#))
    }

    fn info(&self) -> String {
        let (title, version) = (quote(&self.title), quote(env!("CARGO_PKG_VERSION")));
        format!(r#"{{"name":"alovira","title":{title},"version":{version}}}"#)
    }

    fn initialize(&self, params: &Value) -> String {
        let asked = params.get("protocolVersion").and_then(Value::text);
        let version = OLD.into_iter().find(|v| Some(*v) == asked).unwrap_or(OLD[0]);
        let (version, info, help) = (quote(version), self.info(), quote(HELP));
        format!(
            r#""protocolVersion":{version},"capabilities":{{"tools":{{}}}},"serverInfo":{info},"instructions":{help}"#
        )
    }

    /// What all versions have in common. `None` for a method that there is not.
    fn tools(&self, method: &str, params: &Value) -> Option<Result<String, Wrong>> {
        match method {
            "tools/list" => Some(Ok(format!(r#""tools":{TOOLS}"#))),
            "tools/call" => Some(self.call(params)),
            _ => None,
        }
    }

    fn call(&self, params: &Value) -> Result<String, Wrong> {
        let name = params.get("name").and_then(Value::text);
        let name =
            name.ok_or_else(|| Wrong::new(400, -32602, "The name of the tool is missing"))?;
        let nothing = Value::Object(Vec::new());
        let given = params.get("arguments").unwrap_or(&nothing);
        // The agent learns from what is wrong with its arguments, so that is a result.
        let answer = match wish(name, given) {
            None => return Err(Wrong::new(200, -32602, format!("Unknown tool: {name}"))),
            Some(Err(e)) => Err(e),
            Some(Ok((window, wish))) => (self.ask)(window, wish),
        };
        let text = |t: &str| format!(r#"{{"type":"text","text":{}}}"#, quote(t));
        let (content, wrong) = match answer {
            Ok(Sight::Text(t)) => (text(&t), false),
            // The card went away while it drew.
            Ok(Sight::Picture(p)) if p.rgba.is_empty() => {
                (text("The graphics card gave no picture. Try again."), true)
            }
            Ok(Sight::Picture(p)) => {
                let data = base64(&png(&p));
                (format!(r#"{{"type":"image","data":"{data}","mimeType":"image/png"}}"#), false)
            }
            Err(t) => (text(&t), true),
        };
        Ok(format!(r#""content":[{content}],"isError":{wrong}"#))
    }
}

/// Reads the arguments of a tool. `None` when there is no such tool.
fn wish(tool: &str, given: &Value) -> Option<Result<(String, Wish), String>> {
    let tools = read(TOOLS)?;
    let Value::Array(tools) = &tools else { return None };
    let tool = tools.iter().find(|t| t.get("name").and_then(Value::text) == Some(tool))?;
    Some(arguments(tool, given))
}

/// Says what is wrong when the arguments are not of the kinds that a tool names.
fn check_kinds(tool: &Value, given: &Value) -> Result<(), String> {
    let Value::Object(all) = given else { return Err("The arguments are no object.".into()) };
    let schema = tool.get("inputSchema");
    let known = schema.and_then(|s| s.get("properties"));
    for (name, value) in all {
        let kind = known.and_then(|k| k.get(name)).and_then(|p| p.get("type"));
        let sound = match kind.and_then(Value::text) {
            Some("string") => value.text().is_some(),
            Some("boolean") => matches!(value, Value::Bool(_)),
            Some(_) => value.number().is_some(),
            None => return Err(format!("There is no argument {}.", quote(name))),
        };
        if !sound {
            return Err(format!("The argument {} has the wrong type.", quote(name)));
        }
    }
    Ok(())
}

/// Where the arguments that begin with `before` point to.
fn target(given: &Value, before: &str) -> Result<Option<Target>, String> {
    let part = |name: &str| given.get(&format!("{before}{name}"));
    let (name, id) = (part("name").and_then(Value::text), part("id").and_then(Value::text));
    let (x, y) = (part("x").and_then(Value::number), part("y").and_then(Value::number));
    match (name, id, x, y) {
        (None, None, None, None) => Ok(None),
        (Some(n), None, None, None) => Ok(Some(Target::Name(n.into()))),
        (None, Some(i), None, None) => u64::from_str_radix(i, 16)
            .map(|i| Some(Target::Id(Id::from_value(i))))
            .map_err(|_| format!("{} is no id.", quote(i))),
        (None, None, Some(x), Some(y)) => Ok(Some(place(x, y))),
        _ => Err(format!("Use either {before}name, {before}id, or {before}x with {before}y.")),
    }
}

fn arguments(tool: &Value, given: &Value) -> Result<(String, Wish), String> {
    check_kinds(tool, given)?;
    let text = |name: &str| given.get(name).and_then(Value::text);
    let number = |name: &str| given.get(name).and_then(Value::number);
    let need = |before: &str| {
        let missing =
            || format!("Tell where, with {before}name, {before}id, or {before}x and {before}y.");
        target(given, before)?.ok_or_else(missing)
    };
    let is = |name: &str| given.get(name) == Some(&Value::Bool(true));
    let wish = match tool.get("name").and_then(Value::text).unwrap_or_default() {
        "look" => Wish::Look,
        "screenshot" => {
            let scale = number("scale").unwrap_or(1.0);
            if !(0.25..=3.0).contains(&scale) {
                return Err("The scale goes from 0.25 to 3.".into());
            }
            Wish::Shoot(scale)
        }
        "click" => {
            let secondary = match text("button") {
                None | Some("left") => false,
                Some("right") => true,
                Some(b) => {
                    return Err(format!("There is no button {}, only left and right.", quote(b)));
                }
            };
            Wish::Click { on: need("")?, twice: is("double"), secondary }
        }
        "hover" => Wish::Hover(need("")?),
        "drag" => Wish::Drag { from: need("")?, to: need("to_")? },
        "scroll" => {
            let by = vec2(number("right").unwrap_or_default(), number("down").unwrap_or_default());
            Wish::Scroll { over: target(given, "")?, by }
        }
        "type_text" => {
            let text = text("text").ok_or("The argument \"text\" is missing.")?;
            // Each line takes some frames, and the agent does not wait for long.
            if text.split('\n').count() > MOST_LINES {
                return Err(format!("Type at most {MOST_LINES} lines at once."));
            }
            Wish::Write { into: target(given, "")?, text: text.into() }
        }
        "press_key" => {
            let written = text("key").ok_or("The argument \"key\" is missing.")?;
            let (held, key) =
                key(written).ok_or_else(|| format!("There is no key {}.", quote(written)))?;
            if held.command && key == Key::Char('v') {
                return Err("Nothing is pasted from here. Use type_text instead.".into());
            }
            let times = number("times").unwrap_or(1.0);
            if !(1.0..=100.0).contains(&times) || times.fract() != 0.0 {
                return Err("It can be pressed 1 to 100 times.".into());
            }
            Wish::Press { held, key, times: times as u32 }
        }
        _ => return Err("This tool does nothing.".into()),
    };
    Ok((text("window").unwrap_or_default().into(), wish))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use alovira_core::input::Modifiers;

    use super::*;
    use crate::Picture;

    fn request(body: &str, more: &[(&str, &str)]) -> Request {
        let usual = [("host", "127.0.0.1:7777"), ("content-type", "application/json")];
        let all = usual.iter().filter(|u| more.iter().all(|m| m.0 != u.0)).chain(more);
        let headers = all.map(|(n, v)| ((*n).into(), (*v).into())).collect();
        Request { method: "POST".into(), path: "/mcp".into(), headers, body: body.into() }
    }

    /// Answers without a window, and keeps what was wished.
    fn answer(token: Option<&str>, r: &Request) -> (u16, Value, Vec<(String, Wish)>) {
        let wishes = RefCell::new(Vec::new());
        let ask = |window: String, wish: Wish| {
            wishes.borrow_mut().push((window, wish.clone()));
            match wish {
                Wish::Look => Ok(Sight::Text("Window \"A\"\n".into())),
                Wish::Shoot(_) => {
                    Ok(Sight::Picture(Picture { width: 1, height: 1, rgba: vec![1, 2, 3, 255] }))
                }
                _ => Err("Nothing is named \"Gone\".".into()),
            }
        };
        let server = Server { title: "A \"B\"".into(), token: token.map(Into::into), ask };
        let reply = server.answer(r);
        let body =
            if reply.body.is_empty() { Value::Null } else { read(&reply.body).expect("JSON") };
        (reply.status, body, wishes.into_inner())
    }

    fn at<'a>(v: &'a Value, path: &str) -> &'a Value {
        path.split('.').fold(v, |v, name| match (v, name.parse::<usize>()) {
            (Value::Array(all), Ok(i)) => &all[i],
            _ => v.get(name).unwrap_or(&Value::Null),
        })
    }

    fn text<'a>(v: &'a Value, path: &str) -> &'a str {
        at(v, path).text().unwrap_or_else(|| panic!("no {path} in {v:?}"))
    }

    fn code(v: &Value) -> Option<f32> {
        at(v, "error.code").number()
    }

    /// A request of the version of 2026.
    fn new(method: &str, params: &str) -> Request {
        let meta = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;
        let body = format!(
            r#"{{"jsonrpc":"2.0","id":"a","method":"{method}","params":{{{meta}{params}}}}}"#
        );
        let name = read(&body).and_then(|b| at(&b, "params.name").text().map(str::to_owned));
        let mut headers = vec![("mcp-protocol-version", NEW), ("mcp-method", method)];
        headers.extend(name.as_deref().map(|n| ("mcp-name", n)));
        request(&body, &headers)
    }

    #[test]
    fn an_agent_of_an_older_version_begins_with_initialize() {
        let hello = |version: &str| {
            let body = format!(
                r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"{version}","capabilities":{{}},"clientInfo":{{"name":"a","version":"1"}}}}}}"#
            );
            answer(None, &request(&body, &[])).1
        };
        let v = hello("2025-06-18");
        assert_eq!(text(&v, "result.protocolVersion"), "2025-06-18");
        assert_eq!(text(&v, "result.serverInfo.title"), "A \"B\"");
        assert!(matches!(at(&v, "result.capabilities.tools"), Value::Object(_)));
        assert_eq!(text(&hello("1999-01-01"), "result.protocolVersion"), "2025-11-25");

        let told = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        assert_eq!(answer(None, &request(told, &[])).0, 202);
        let version = [("mcp-protocol-version", "2025-06-18")];
        let ping = request(r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#, &version);
        assert!(matches!(at(&answer(None, &ping).1, "result"), Value::Object(o) if o.is_empty()));
        let list = request(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#, &version);
        assert_eq!(text(&answer(None, &list).1, "result.tools.0.name"), "look");
        let other = [("mcp-protocol-version", "1999-01-01")];
        let (status, v, _) = answer(None, &request(&list.body, &other));
        assert_eq!((status, code(&v)), (400, Some(-32022.0)));
        let none = request(r#"{"jsonrpc":"2.0","id":2,"method":"prompts/list"}"#, &version);
        assert_eq!(code(&answer(None, &none).1), Some(-32601.0));
    }

    #[test]
    fn a_request_of_the_new_version_stands_for_itself() {
        let (status, v, _) = answer(None, &new("server/discover", ""));
        assert_eq!((status, text(&v, "id")), (200, "a"));
        assert_eq!(text(&v, "result.resultType"), "complete");
        assert_eq!(text(&v, "result.supportedVersions.0"), NEW);
        let (_, v, _) = answer(None, &new("tools/list", ""));
        assert_eq!(text(&v, "result.cacheScope"), "private");
        let (_, v, wishes) =
            answer(None, &new("tools/call", r#","name":"look","arguments":{"window":"b"}"#));
        assert_eq!(text(&v, "result.content.0.text"), "Window \"A\"\n");
        assert_eq!(wishes, [("b".into(), Wish::Look)]);

        let (status, v, _) = answer(None, &new("ping", ""));
        assert_eq!((status, code(&v)), (404, Some(-32601.0)), "it is gone");
        let mut r = new("tools/list", "");
        r.headers.retain(|h| h.0 != "mcp-method");
        let (status, v, _) = answer(None, &r);
        assert_eq!((status, code(&v)), (400, Some(-32020.0)));
        let mut r = new("tools/call", r#","name":"look""#);
        r.headers.iter_mut().filter(|h| h.0 == "mcp-name").for_each(|h| h.1 = "click".into());
        let (status, v, wishes) = answer(None, &r);
        assert_eq!((status, code(&v), wishes.len()), (400, Some(-32020.0), 0));
        let r = new("tools/list", "");
        let r = Request { body: r.body.replace(NEW, "2030-01-01"), ..r };
        let (status, v, _) = answer(None, &r);
        assert_eq!((status, code(&v)), (400, Some(-32022.0)));
        assert_eq!(text(&v, "error.data.requested"), "2030-01-01");
    }

    #[test]
    fn what_comes_from_elsewhere_is_turned_away() {
        let look = new("tools/call", r#","name":"look""#);
        let with = |name: &str, value: &str| {
            let mut r = look.clone();
            r.headers.retain(|h| h.0 != name);
            r.headers.push((name.into(), value.into()));
            r
        };
        let status = |token, r: &Request| {
            let (status, _, wishes) = answer(token, r);
            assert_eq!(wishes.len(), usize::from(status == 200), "nothing happens then");
            status
        };
        assert_eq!(status(None, &look), 200);
        assert_eq!(status(None, &with("host", "evil.example")), 403);
        assert_eq!(status(None, &with("origin", "https://evil.example")), 403);
        assert_eq!(status(None, &with("content-type", "text/plain")), 415);
        assert_eq!(status(None, &Request { method: "GET".into(), ..look.clone() }), 405);
        assert_eq!(status(None, &Request { path: "/".into(), ..look.clone() }), 404);
        let secret = Some("s3cret");
        assert_eq!(status(secret, &look), 401);
        for wrong in ["Bearer other!", "Bearer s3cre", "Basic s3cret", "s3cret", "Bearer "] {
            assert_eq!(status(secret, &with("authorization", wrong)), 401, "{wrong}");
        }
        assert_eq!(status(secret, &with("authorization", "bearer s3cret")), 200);
    }

    #[test]
    fn what_is_no_request_is_refused() {
        let sent = |body: &str| {
            let (status, v, _) = answer(None, &request(body, &[]));
            (status, code(&v))
        };
        assert_eq!(sent("{"), (400, Some(-32700.0)));
        for body in [
            "[]",
            "1",
            r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#,
            r#"{"jsonrpc":"2.0","id":1}"#,
        ] {
            assert_eq!(sent(body), (400, Some(-32600.0)), "{body}");
        }
        assert_eq!(sent(r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#).0, 400);
        let unknown = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"fly"}}"#;
        assert_eq!(sent(unknown).1, Some(-32602.0));
        assert_eq!(sent(&unknown.replace(r#""name":"fly""#, "")).1, Some(-32602.0));
    }

    /// Calls a tool. Returns what is wished, or what the agent reads when its arguments are wrong.
    fn call(tool: &str, arguments: &str) -> Result<Wish, String> {
        let r = new("tools/call", &format!(r#","name":"{tool}","arguments":{arguments}"#));
        let (_, v, mut wishes) = answer(None, &r);
        match wishes.pop() {
            Some((_, wish)) => Ok(wish),
            None => {
                assert_eq!(at(&v, "result.isError"), &Value::Bool(true), "{v:?}");
                Err(text(&v, "result.content.0.text").into())
            }
        }
    }

    #[test]
    fn every_tool_reads_its_arguments() {
        let save = || Target::Name("Save".into());
        assert_eq!(call("look", "{}"), Ok(Wish::Look));
        assert_eq!(call("screenshot", r#"{"scale":2}"#), Ok(Wish::Shoot(2.0)));
        let click = Wish::Click { on: save(), twice: true, secondary: true };
        assert_eq!(call("click", r#"{"name":"Save","double":true,"button":"right"}"#), Ok(click));
        assert_eq!(
            call("hover", r#"{"id":"ff"}"#),
            Ok(Wish::Hover(Target::Id(Id::from_value(255))))
        );
        let drag = Wish::Drag { from: save(), to: place(1.0, 2.5) };
        assert_eq!(call("drag", r#"{"name":"Save","to_x":1,"to_y":2.5}"#), Ok(drag));
        let scroll = Wish::Scroll { over: None, by: vec2(0.0, 300.0) };
        assert_eq!(call("scroll", r#"{"down":300}"#), Ok(scroll));
        let write = Wish::Write { into: Some(save()), text: "a\nb".into() };
        assert_eq!(call("type_text", r#"{"text":"a\nb","name":"Save"}"#), Ok(write));
        let press = Wish::Press { held: Modifiers::default(), key: Key::Down, times: 3 };
        assert_eq!(call("press_key", r#"{"key":"Down","times":3}"#), Ok(press));
    }

    #[test]
    fn wrong_arguments_do_nothing_and_say_what_is_wrong() {
        for (tool, arguments, word) in [
            ("click", "{}", "Tell where"),
            ("click", r#"{"x":1}"#, "x with y"),
            ("click", r#"{"name":"a","id":"1"}"#, "either"),
            ("click", r#"{"id":"no"}"#, "no id"),
            ("click", r#"{"x":"1","y":2}"#, "wrong type"),
            ("click", r#"{"x":1e99,"y":2}"#, "wrong type"),
            ("click", r#"{"name":"a","button":"middle"}"#, "no button"),
            ("click", r#"{"nmae":"a"}"#, "nmae"),
            ("click", "[]", "no object"),
            ("drag", r#"{"name":"a"}"#, "to_name"),
            ("screenshot", r#"{"scale":100}"#, "0.25 to 3"),
            ("type_text", "{}", "text"),
            ("press_key", r#"{"key":"Hyper+a"}"#, "no key"),
            // It pastes on every system. On a Mac, Control does something else.
            ("press_key", r#"{"key":"Cmd+V"}"#, "type_text"),
            ("press_key", r#"{"key":"a","times":100000}"#, "1 to 100"),
            ("type_text", &format!(r#"{{"text":"{}"}}"#, r"\n".repeat(200)), "200 lines"),
        ] {
            let said = call(tool, arguments).expect_err("it is wrong");
            assert!(said.contains(word), "{tool} {arguments}: {said}");
        }
    }

    #[test]
    fn a_picture_is_an_image_and_what_went_wrong_is_marked() {
        let (_, v, _) = answer(None, &new("tools/call", r#","name":"screenshot""#));
        assert_eq!(text(&v, "result.content.0.mimeType"), "image/png");
        assert!(text(&v, "result.content.0.data").starts_with("iVBORw0KGgo"), "it is a PNG file");
        let (_, v, _) =
            answer(None, &new("tools/call", r#","name":"click","arguments":{"name":"Gone"}"#));
        assert_eq!(at(&v, "result.isError"), &Value::Bool(true));
        assert!(text(&v, "result.content.0.text").contains("Gone"));
    }

    #[test]
    fn a_card_that_gives_no_pixels_makes_no_picture() {
        let ask = |_: String, _: Wish| {
            Ok(Sight::Picture(Picture { width: 9, height: 9, rgba: Vec::new() }))
        };
        let server = Server { title: "A".into(), token: None, ask };
        let reply = server.answer(&new("tools/call", r#","name":"screenshot""#));
        let v = read(&reply.body).expect("JSON");
        assert_eq!(at(&v, "result.isError"), &Value::Bool(true));
        assert!(text(&v, "result.content.0.text").contains("graphics card"));
    }
}
