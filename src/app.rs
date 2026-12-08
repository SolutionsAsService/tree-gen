use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::inertia;

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::routes;

/// With no `APP_KEY` in the environment and no `.env` file (a deployed binary), make a random key for this
/// process. The app keeps nothing in sessions, so a key that changes on restart costs nothing, and no secret
/// has to sit in a public `fluid.json`.
fn ephemeral_key() -> Option<String> {
    if std::env::var_os("APP_KEY").is_some() || std::path::Path::new(".env").exists() {
        return None;
    }
    let mut bytes = [0u8; 32];
    let filled = std::fs::File::open("/dev/urandom").and_then(|mut f| std::io::Read::read_exact(&mut f, &mut bytes));
    if filled.is_err() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        let mut rng = crate::trees::Rng::new(nanos ^ u64::from(std::process::id()));
        bytes
            .chunks_mut(8)
            .for_each(|c| c.copy_from_slice(&rng.next_u64().to_le_bytes()[..c.len()]));
    }
    Some(format!("base64:{}", base64(&bytes)))
}

fn base64(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |a, (i, b)| a | (*b as u32) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
        out.extend(std::iter::repeat_n('=', 3 - chunk.len()));
    }
    out
}

pub fn configure() -> ApplicationBuilder {
    let builder = Application::configure()
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        });
    match ephemeral_key() {
        Some(key) => builder.with_envs([("APP_KEY", key.as_str())]),
        None => builder,
    }
}

pub fn create() -> Application {
    configure().create()
}
