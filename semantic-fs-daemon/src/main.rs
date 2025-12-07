mod config;
mod daemon;

use crate::config::load_or_default;
use crate::daemon::Daemon;

fn main() {
    let cfg = load_or_default();
    let daemon = Daemon::new(cfg);

    daemon.start();
}
