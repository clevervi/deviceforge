use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread::{self, JoinHandle};

/// Runs a single-connection TCP handler in a background thread.
///
/// The server binds to an ephemeral localhost port and exposes its address
/// immediately, which makes fake ADB and HTTP-style integrations deterministic.
pub struct ScriptedServer {
    addr: SocketAddr,
    handle: JoinHandle<()>,
}

impl ScriptedServer {
    pub fn spawn_once<F>(handler: F) -> std::io::Result<Self>
    where
        F: FnOnce(TcpStream) + Send + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let handle = thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                handler(stream);
            }
        });
        Ok(Self { addr, handle })
    }

    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn join(self) {
        let _ = self.handle.join();
    }
}
