use mackerel_plugin::Plugin;
use mackerel_plugin_loadavg::LoadavgPlugin;

fn main() {
    if let Err(err) = (LoadavgPlugin {}).run() {
        eprintln!("{}: {}", env!("CARGO_BIN_NAME"), err);
        std::process::exit(1);
    }
}
