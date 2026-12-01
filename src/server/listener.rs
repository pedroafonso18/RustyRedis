use std::net::TcpListener;

pub fn listen(ip : &str) {
    let Ok(listener) = TcpListener::bind(ip) else {
        return;
    };

    for stream in listener.incoming() {
        match stream {
            Ok(_) => println!("Connected"),
            Err(err) => eprintln!("Error: {}", err)
        };
    }
}