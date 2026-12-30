//! Lets an agent look at a program and use it, while you develop it.

mod http;
mod json;
mod png;
mod protocol;
mod visit;

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;
use std::{fmt, io};

use alovira_core::context::Command;

use self::protocol::Server;
use self::visit::Answer;
pub(crate) use self::visit::{Ask, Finish, Sight, Visit, describe};
use crate::time::Instant;
use crate::{Error, ErrorKind, Headless, Program};

/// Lets an agent, such as a coding assistant, see a program and use it, over the Model Context
/// Protocol.
///
/// The agent reads what is in the window, takes pictures of it, clicks, drags, scrolls and types. It
/// finds the program at `http://127.0.0.1:7777/mcp`, with the port of your choice.
///
/// This is for programs that you develop. Whoever reaches it can do all that you can do in the
/// program, so do not turn it on in what you give to others. It only listens to this computer, and
/// pages in a browser are turned away. Where other people have accounts on it, also set a
/// [`Mcp::token`].
///
/// ```no_run
/// use alovira_shell::{App, Mcp};
///
/// # fn main() -> Result<(), alovira_shell::Error> {
/// let mut app = App::new("Notes");
/// if cfg!(debug_assertions) {
///     app = app.mcp(Mcp::new(7777));
/// }
/// app.run(|ui: &mut alovira_core::Ui| {})
/// # }
/// ```
#[derive(Clone, PartialEq, Eq)]
#[must_use = "hand it to `App::mcp` or `Headless::serve`"]
pub struct Mcp {
    port: u16,
    token: Option<String>,
}

impl Mcp {
    /// How long an agent waits for a program that does not answer.
    const PATIENCE: Duration = Duration::from_secs(20);

    /// Listens to agents on this port of the computer itself.
    pub fn new(port: u16) -> Self {
        Self { port, token: None }
    }

    /// Only answers agents that know this secret, which they send as `Authorization: Bearer`. Read it
    /// from the environment rather than writing it into the program.
    pub fn token(mut self, secret: impl Into<String>) -> Self {
        self.token = Some(secret.into());
        self
    }

    /// Starts to listen. `send` hands a wish to the program and returns whether it still runs.
    /// Returns the port.
    pub(crate) fn open(
        self,
        title: &str,
        send: impl Fn(Ask) -> bool + Send + Sync + 'static,
    ) -> io::Result<u16> {
        let ask = move |window, wish| -> Answer {
            let (answer, wait) = mpsc::sync_channel(1);
            let until = Instant::now() + Self::PATIENCE;
            if !send(Ask { window, wish, answer, until }) {
                return Err("The program has ended.".into());
            }
            wait.recv_timeout(Self::PATIENCE).unwrap_or_else(|e| {
                Err(match e {
                    RecvTimeoutError::Timeout => "The program does not answer.".into(),
                    // Its other half goes away together with the window.
                    RecvTimeoutError::Disconnected => "The window was closed.".into(),
                })
            })
        };
        let server = Server { title: title.to_owned(), token: self.token, ask };
        http::listen(self.port, move |r| server.answer(r))
    }
}

/// Keeps the secret out of logs.
impl fmt::Debug for Mcp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let token = self.token.as_ref().map(|_| "…");
        f.debug_struct("Mcp").field("port", &self.port).field("token", &token).finish()
    }
}

impl Headless {
    /// Lets agents use the program without a window, for example on a server, until the program closes
    /// its window. Fails when another program has the port.
    pub fn serve(&mut self, program: &mut impl Program, mcp: Mcp) -> Result<(), Error> {
        let (send, wishes) = mpsc::channel();
        mcp.open("Alovira", move |ask| send.send(ask).is_ok())
            .map_err(|e| Error::new(ErrorKind::Port, format_args!("agents cannot connect: {e}")))?;
        for ask in wishes {
            if !ask.window.is_empty() {
                _ = ask.answer.send(Err("There is only the main window here.".into()));
                continue;
            }
            let visit = Visit::new(ask);
            if visit.is_too_late(Instant::now()) {
                continue;
            }
            self.visit(program, visit);
            // Nobody else looks at them here, and a server may run for long.
            if self.commands.drain(..).any(|c| matches!(c, Command::Close)) {
                break;
            }
        }
        Ok(())
    }

    fn visit(&mut self, program: &mut impl Program, mut visit: Visit) {
        self.ctx.set_accessibility(true);
        let finish = loop {
            self.step(program, 1.0 / 60.0, visit.next());
            let Some(out) = &self.output else { continue };
            if let Some(finish) = visit.follow(out, self.viewport(), self.time()) {
                break finish;
            }
        };
        let answer = finish.map(|finish| match finish {
            Finish::Describe => Sight::Text(match &self.output {
                Some(out) => {
                    let size = self.viewport().size;
                    describe("Alovira", self.ctx.theme.dark, &[], out, size)
                }
                None => String::new(),
            }),
            Finish::Shoot(scale) => Sight::Picture(self.picture_at(scale)),
        });
        visit.answer(answer);
    }
}
