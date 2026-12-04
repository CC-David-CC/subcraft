//! Browser Files bridge. The shell owns all workspace reads and writes.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

use js_sys::{Object, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;

use super::SubcraftApp;

thread_local! {
    pub(crate) static RUNNER: eframe::WebRunner = eframe::WebRunner::new();
    static PROJECT: Cell<u64> = const { Cell::new(0) };
    static REQUEST: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn with_app<T>(f: impl FnOnce(&mut SubcraftApp) -> T) -> Option<T> {
    RUNNER.with(|runner| runner.app_mut::<SubcraftApp>().map(|mut app| f(&mut app)))
}

fn error(message: &str) -> JsValue {
    js_sys::Error::new(message).into()
}

fn busy(app: &SubcraftApp) -> bool {
    app.state.pen.is_editing() || app.state.pen.is_pending() ||
        app.state.asset_preview.is_applying() || app.state.painting || app.state.uv.painting
}

fn project_path(name: &str) -> Result<PathBuf, JsValue> {
    if name.is_empty() || name.contains(['/', '\\']) || name.chars().any(char::is_control) ||
        !name.to_ascii_lowercase().ends_with(".subcraft") {
        return Err(error("Choose a .subcraft project"));
    }
    Ok(Path::new("/workspace").join(name))
}

pub(crate) fn note_project_changed() {
    PROJECT.with(|project| project.set(project.get().wrapping_add(1)));
}

pub(crate) fn embedded() -> bool {
    web_sys::window()
        .and_then(|window| Reflect::get(&window, &"subcraftWebOS".into()).ok())
        .and_then(|flag| flag.as_bool()) == Some(true)
}

pub(crate) fn request(kind: &str) -> bool {
    let embedded = embedded();
    if embedded {
        REQUEST.with(|request| request.replace(Some(kind.into())));
    }
    embedded
}

#[wasm_bindgen]
pub fn workspace_ready() -> bool {
    with_app(|app| app.frames > 0).unwrap_or(false)
}

#[wasm_bindgen]
pub fn project_identity() -> String {
    PROJECT.with(|project| project.get().to_string())
}

#[wasm_bindgen]
pub fn project_dirty() -> bool {
    with_app(|app| app.state.session.is_modified() || busy(app)).unwrap_or(false)
}

#[wasm_bindgen]
pub fn open_project(name: &str, bytes: &[u8]) -> Result<bool, JsValue> {
    let path = project_path(name)?;
    with_app(|app| {
        if busy(app) {
            return Err(error("Finish the current edit before opening a project"));
        }
        subcraft_core::vfs::insert(&path, bytes.to_vec());
        let result = subcraft_app::Session::open_project(&path);
        subcraft_core::vfs::remove(&path);
        app.state.set_session(result.map_err(|message| error(&message))?);
        Ok(true)
    }).ok_or_else(|| error("SubCraft is starting"))?
}

fn revision(app: &SubcraftApp) -> String {
    let session = &app.state.session;
    format!("{}:{}:{}", project_identity(), session.revision(), session.maps_generation())
}

#[wasm_bindgen]
pub fn project_snapshot() -> Result<JsValue, JsValue> {
    with_app(|app| {
        if busy(app) {
            return Err(error("Finish the current edit before saving"));
        }
        let session = &app.state.session;
        let name = format!("{}.subcraft", session.export_name());
        let bytes = session.snapshot().encode().map_err(|message| error(&message))?;
        let snapshot = Object::new();
        Reflect::set(&snapshot, &"name".into(), &name.into())?;
        Reflect::set(&snapshot, &"bytes".into(), &Uint8Array::from(bytes.as_slice()))?;
        Reflect::set(&snapshot, &"revision".into(), &revision(app).into())?;
        Ok(snapshot.into())
    }).ok_or_else(|| error("SubCraft is starting"))?
}

#[wasm_bindgen]
pub fn project_saved(saved_revision: &str, name: &str) -> Result<bool, JsValue> {
    let path = project_path(name)?;
    Ok(with_app(|app| {
        if saved_revision != revision(app) || busy(app) {
            return false;
        }
        app.state.session.acknowledge_saved(path);
        true
    }).unwrap_or(false))
}

#[wasm_bindgen]
pub fn take_file_request() -> Option<String> {
    REQUEST.with(|request| request.take())
}
