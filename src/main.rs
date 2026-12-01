mod server;
mod constants;

use server::listener::listen;

fn main() {
    listen(constants::IP);
}
