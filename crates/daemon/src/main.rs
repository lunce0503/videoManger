#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode as Code},
    response::Html,
    routing::{get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    sync::{Arc, Mutex},
    time::Instant,
};
use tokio::net::TcpListener;
use uuid::Uuid;

type App = Arc<Mutex<Server>>;
type Result<T> = std::result::Result<T, Code>;
#[derive(Clone, Serialize, Deserialize)]
struct Device {
    name: String,
    active: bool,
}
#[derive(Clone, Serialize, Deserialize)]
struct Config {
    admin: String,
    devices: BTreeMap<String, Device>,
    overlay: Option<String>,
    opacity: u8,
}
struct Frame {
    data: Bytes,
    size: (u16, u16),
    at: Instant,
}
struct Server {
    config: Config,
    frames: BTreeMap<String, Frame>,
    address: String,
}
fn key() -> String {
    Uuid::new_v4().simple().to_string()
}
fn token(h: &HeaderMap) -> Result<&str> {
    h.get("authorization")
        .and_then(|v| v.to_str().ok()?.strip_prefix("Bearer "))
        .ok_or(Code::UNAUTHORIZED)
}
impl Server {
    fn check(&self, h: &HeaderMap) -> Result<()> {
        if token(h)? != self.config.admin {
            return Err(Code::UNAUTHORIZED);
        }
        Ok(())
    }
    fn device(&self, id: &str) -> Result<()> {
        if !self.config.devices.get(id).is_some_and(|d| d.active) {
            return Err(Code::FORBIDDEN);
        }
        Ok(())
    }
}
fn save(c: &Config) -> std::io::Result<()> {
    fs::write("state.tmp", serde_json::to_vec_pretty(c)?)?;
    fs::rename("state.tmp", "state.json")
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Command {
    Register { name: String },
    Start { id: String },
    Stop { id: String },
    Remove { id: String },
    Overlay { id: Option<String>, opacity: u8 },
}
async fn command(State(app): State<App>, h: HeaderMap, Json(cmd): Json<Command>) -> Result<Code> {
    let mut s = app.lock().unwrap();
    s.check(&h)?;
    let mut c = s.config.clone();
    match cmd {
        Command::Register { name } => {
            if name.trim().is_empty() || name.len() > 100 || c.devices.len() >= 16 {
                return Err(Code::BAD_REQUEST);
            }
            c.devices.insert(key(), Device { name, active: true });
        }
        Command::Start { id } => c.devices.get_mut(&id).ok_or(Code::NOT_FOUND)?.active = true,
        Command::Stop { id } => {
            c.devices.get_mut(&id).ok_or(Code::NOT_FOUND)?.active = false;
            if c.overlay.as_ref() == Some(&id) {
                c.overlay = None
            }
        }
        Command::Remove { id } => {
            c.devices.remove(&id);
            if c.overlay.as_ref() == Some(&id) {
                c.overlay = None
            }
        }
        Command::Overlay { id, opacity } => {
            if let Some(k) = &id {
                s.device(k)?
            }
            c.overlay = id;
            c.opacity = opacity.clamp(10, 100)
        }
    }
    save(&c).map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
    s.frames
        .retain(|k, _| c.devices.get(k).is_some_and(|d| d.active));
    s.config = c;
    Ok(Code::NO_CONTENT)
}
async fn status(State(app): State<App>, h: HeaderMap) -> Result<Json<serde_json::Value>> {
    let s = app.lock().unwrap();
    s.check(&h)?;
    let mut v = serde_json::json!({"address":s.address,"devices":s.config.devices,"overlay":s.config.overlay,"opacity":s.config.opacity,"windows":cfg!(windows)});
    for (k, f) in &s.frames {
        v["devices"][k]["size"] = serde_json::json!(f.size);
        v["devices"][k]["live"] = serde_json::json!(f.at.elapsed().as_secs() < 3);
    }
    Ok(Json(v))
}
async fn frame(
    State(app): State<App>,
    Path(id): Path<String>,
    h: HeaderMap,
) -> Result<([(&'static str, &'static str); 2], Bytes)> {
    let s = app.lock().unwrap();
    s.check(&h)?;
    let f = s.frames.get(&id).ok_or(Code::NOT_FOUND)?;
    Ok((
        [
            ("content-type", "image/jpeg"),
            ("cache-control", "no-store"),
        ],
        f.data.clone(),
    ))
}
async fn receive(State(app): State<App>, h: HeaderMap, data: Bytes) -> Result<Code> {
    let id = token(&h)?;
    app.lock().unwrap().device(id)?;
    static LIMIT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);
    let permit = LIMIT.try_acquire().map_err(|_| Code::TOO_MANY_REQUESTS)?;
    let (data, size) = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let size = vm_media::dimensions(&data);
        (data, size)
    })
    .await
    .map_err(|_| Code::BAD_REQUEST)?;
    let mut s = app.lock().unwrap();
    s.device(id)?;
    s.frames.insert(
        id.into(),
        Frame {
            data,
            size: size.ok_or(Code::BAD_REQUEST)?,
            at: Instant::now(),
        },
    );
    Ok(Code::NO_CONTENT)
}
#[tokio::main]
async fn main() -> std::io::Result<()> {
    #[cfg(unix)]
    use std::os::unix::fs::DirBuilderExt;
    let home = std::env::var_os("VM_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(
                std::env::var_os(if cfg!(windows) {
                    "LOCALAPPDATA"
                } else {
                    "HOME"
                })
                .unwrap(),
            )
            .join(".videoManager")
        });
    let mut dir = fs::DirBuilder::new();
    #[cfg(unix)]
    dir.mode(0o700);
    dir.recursive(true).create(&home)?;
    std::env::set_current_dir(home)?;
    let admin = TcpListener::bind("127.0.0.1:7810").await?;
    let ingress =
        TcpListener::bind(std::env::var("VM_BIND").unwrap_or("127.0.0.1:7811".into())).await?;
    let config: Config = if std::path::Path::new("state.json").try_exists()? {
        serde_json::from_slice(&fs::read("state.json")?)?
    } else {
        let c = Config {
            admin: key(),
            devices: BTreeMap::new(),
            overlay: None,
            opacity: 85,
        };
        save(&c)?;
        c
    };
    println!("http://127.0.0.1:7810/#{}", config.admin);
    let app = Arc::new(Mutex::new(Server {
        config,
        address: ingress.local_addr()?.to_string(),
        frames: BTreeMap::new(),
    }));
    let ui = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../../../apps/desktop/index.html")) }),
        )
        .route("/state", get(status))
        .route("/command", post(command))
        .route("/frame/{id}", get(frame))
        .with_state(app.clone());
    let net = Router::new().route("/frame", put(receive)).with_state(app);
    #[cfg(windows)]
    let mut tray = {
        use std::os::windows::process::CommandExt;
        fs::write(
            "tray.ps1",
            include_bytes!("../../../platform/windows/tray.ps1"),
        )?;
        std::process::Command::new("powershell.exe")
            .creation_flags(0x08000000)
            .args([
                "-NoProfile",
                "-STA",
                "-File",
                "tray.ps1",
                &std::process::id().to_string(),
            ])
            .spawn()?
    };
    let result = tokio::try_join!(async { axum::serve(admin, ui).await }, async {
        axum::serve(ingress, net).await
    });
    #[cfg(windows)]
    let _ = tray.kill();
    result.map(|_| ())
}
