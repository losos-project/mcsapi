//! The bytes of the wire protocol: requests out, and the few events in that
//! the app has to answer.

use std::io::{ErrorKind, Read as _, Write as _};

use super::{super::Session, App};

/// An argument of a request.
pub(super) enum Arg<'a> {
    Number(i32),
    Id(u32),
    Text(&'a str),
}

use Arg::{Id, Number, Text};

/// `wl_display`, which every connection starts with.
pub(super) const DISPLAY: u32 = 1;

impl App {
    /// Sends request `opcode` of `object`.
    pub(super) fn send(&mut self, object: u32, opcode: u32, args: &[Arg<'_>]) {
        let mut body = Vec::new();
        for arg in args {
            match arg {
                Number(n) => body.extend(n.to_ne_bytes()),
                Id(id) => body.extend(id.to_ne_bytes()),
                Text(text) => {
                    let len = u32::try_from(text.len() + 1).unwrap();
                    body.extend(len.to_ne_bytes());
                    body.extend(text.as_bytes());
                    body.resize((body.len() + 1).next_multiple_of(4), 0);
                }
            }
        }
        let size = u32::try_from(body.len() + 8).unwrap();
        self.socket.write_all(&object.to_ne_bytes()).unwrap();
        let head = size << 16 | opcode;
        self.socket.write_all(&head.to_ne_bytes()).unwrap();
        self.socket.write_all(&body).unwrap();
    }

    /// [`App::send`] for a request whose first argument is a new object.
    pub(super) fn make(&mut self, object: u32, opcode: u32, args: &[Arg<'_>]) -> u32 {
        self.last_id += 1;
        let id = self.last_id;
        let args: Vec<_> = std::iter::once(Id(id))
            .chain(args.iter().map(|a| match a {
                Number(n) => Number(*n),
                Id(id) => Id(*id),
                Text(text) => Text(text),
            }))
            .collect();
        self.send(object, opcode, &args);
        id
    }

    /// The global `interface`, bound at version 1 when first asked for.
    pub(super) fn global(&mut self, interface: &str) -> u32 {
        let (name, bound) = self.globals[interface];
        bound.unwrap_or_else(|| {
            self.last_id += 1;
            let id = self.last_id;
            let args = [Id(name), Text(interface), Number(1), Id(id)];
            self.send(self.registry, 0, &args);
            self.globals.insert(interface.into(), (name, Some(id)));
            id
        })
    }

    /// Has the session handle every request so far, and reads its answers.
    pub(super) fn turn(&mut self, session: &mut Session) {
        session.turn();
        let mut bytes = Vec::new();
        let end = self.socket.read_to_end(&mut bytes).unwrap_err();
        assert_eq!(end.kind(), ErrorKind::WouldBlock);
        let word = |bytes: &[u8]| u32::from_ne_bytes(bytes[..4].try_into().unwrap());
        let mut rest = bytes.as_slice();
        while !rest.is_empty() {
            let (object, head) = (word(rest), word(&rest[4..]));
            let (event, after) = rest.split_at((head >> 16) as usize);
            rest = after;
            let (opcode, body) = (head & 0xffff, &event[8..]);
            if object == DISPLAY && opcode == 0 {
                panic!("protocol error: {}", String::from_utf8_lossy(body));
            } else if object == self.registry {
                let end = 8 + word(&body[4..]) as usize - 1;
                let interface = String::from_utf8(body[8..end].to_vec()).unwrap();
                self.globals.insert(interface, (word(body), None));
            } else if let Some(serial) = self.configures.get_mut(&object) {
                *serial = word(body).cast_signed();
            }
        }
    }
}
