use std::net::TcpListener;
use crate::server::process;

pub fn listen(ip : &str) {
    let Ok(listener) = TcpListener::bind(ip) else {
        return;
    };

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                std::thread::spawn(move || {
                    if let Err(err) = process::process(stream) {
                        eprintln!("Error: {}", err);
                    }
                });
            },
            Err(err) => eprintln!("Error: {}", err)
        };
    }
}
