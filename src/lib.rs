pub mod engine;
pub mod handler;
pub mod screen;

use std::io::{stdout, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::engine::Object;

/// By AI
pub fn on_render_callback(_obj: &mut Object) {
    let esc = 27 as char;

    // 1️⃣ Get current UNIX timestamp
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    // Choose target line (ANSI is 1-based)
    let target_line = 11;

    print!(
        "{esc}[s\
         {esc}[{line};1H\
         {esc}[2K\
         Unix time: {time}\
         {esc}[u",
        esc = esc,
        line = target_line,
        time = now
    );

    stdout().flush().unwrap();
}
