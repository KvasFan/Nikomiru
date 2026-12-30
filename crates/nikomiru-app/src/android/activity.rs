// SPDX-License-Identifier: GPL-3.0-only

//! The app's activity (`NikomiruActivity` in `packaging/android/java`,
//! PORT-006): what it tells the event loop (the keyboard's text, files other
//! apps open, the dark theme, the window's insets) and what is asked of it
//! (the keyboard, the clipboard, the full screen, the microphone).

use std::path::Path;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, PoisonError};

use jni::objects::{JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jint};
use jni::{Env, EnvUnowned, jni_sig, jni_str};

use super::with_activity;

/// What the activity tells the event loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Text typed for good.
    Commit(String),
    /// Text still composed; empty: no longer.
    Compose(String),
    /// Characters deleted before and after the cursor.
    Delete(u32, u32),
    /// A key without a character, an edit (`paste`, `copy`, `cut`, `all`), or
    /// the keyboard `hidden` by the user.
    Edit(String),
    /// A file or an address to open.
    Open(String),
    /// The system's dark theme.
    Dark(bool),
    /// The insets ([`insets`]) or the density ([`scale`]) changed.
    Insets,
}

type Sink = Box<dyn Fn(Event) + Send>;

/// Where the events go, and those that came before there was a place.
static SINK: Mutex<(Option<Sink>, Vec<Event>)> = Mutex::new((None, Vec::new()));

/// The pixels of each edge the bars, the cutout and the keyboard cover: left,
/// top, right, bottom.
static INSETS: Mutex<Option<[i32; 4]>> = Mutex::new(None);

/// The screen's dots per inch, 0 before the activity tells.
static DENSITY: AtomicI32 = AtomicI32::new(0);

/// Sends the activity's events to `sink`, first those already there.
pub fn listen(sink: impl Fn(Event) + Send + 'static) {
    let mut to = SINK.lock().unwrap_or_else(PoisonError::into_inner);
    for event in std::mem::take(&mut to.1) {
        sink(event);
    }
    to.0 = Some(Box::new(sink));
}

fn send(event: Event) {
    let mut to = SINK.lock().unwrap_or_else(PoisonError::into_inner);
    match &to.0 {
        Some(sink) => sink(event),
        // only what was asked at the start matters later
        None if matches!(event, Event::Open(_)) => to.1.push(event),
        None => {}
    }
}

/// The insets, once the window has some.
pub fn insets() -> Option<[i32; 4]> {
    *INSETS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The pixels of a point (160 to the inch), once known. winit's own number is
/// the one the window started with: Android gives an activity other resources
/// when the density changes, and the native ones stay as they were.
pub fn scale() -> Option<f32> {
    let dpi = DENSITY.load(Ordering::Relaxed);
    (dpi > 0).then(|| dpi as f32 / 160.0)
}

/// Reads a Java string and sends what `event` makes of it.
fn text_event(mut env: EnvUnowned<'_>, text: &JString<'_>, event: fn(String) -> Event) {
    env.with_env(|env| -> jni::errors::Result<()> {
        if !text.is_null() {
            send(event(text.try_to_string(env)?));
        }
        Ok(())
    })
    .resolve::<jni::errors::LogErrorAndDefault>();
}

// SAFETY: (all of the exports below) Java calls each by its mangled name with
// the arguments its `native` declaration in NikomiruActivity gives it, and no
// other symbol has these names.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_kvasfan_nikomiru_NikomiruActivity_nativeCommit<'l>(
    env: EnvUnowned<'l>,
    _class: JClass<'l>,
    text: JString<'l>,
) {
    text_event(env, &text, Event::Commit);
}

// SAFETY: as above.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_kvasfan_nikomiru_NikomiruActivity_nativeCompose<'l>(
    env: EnvUnowned<'l>,
    _class: JClass<'l>,
    text: JString<'l>,
) {
    text_event(env, &text, Event::Compose);
}

// SAFETY: as above.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_kvasfan_nikomiru_NikomiruActivity_nativeEdit<'l>(
    env: EnvUnowned<'l>,
    _class: JClass<'l>,
    action: JString<'l>,
) {
    text_event(env, &action, Event::Edit);
}

// SAFETY: as above.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_kvasfan_nikomiru_NikomiruActivity_nativeOpen<'l>(
    env: EnvUnowned<'l>,
    _class: JClass<'l>,
    target: JString<'l>,
) {
    text_event(env, &target, Event::Open);
}

// SAFETY: as above.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_kvasfan_nikomiru_NikomiruActivity_nativeDelete<'l>(
    _env: EnvUnowned<'l>,
    _class: JClass<'l>,
    before: jint,
    after: jint,
) {
    let count = |n: jint| u32::try_from(n).unwrap_or(0).min(10_000);
    send(Event::Delete(count(before), count(after)));
}

// SAFETY: as above.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_kvasfan_nikomiru_NikomiruActivity_nativeDark<'l>(
    _env: EnvUnowned<'l>,
    _class: JClass<'l>,
    dark: jboolean,
) {
    send(Event::Dark(dark));
}

// SAFETY: as above.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_kvasfan_nikomiru_NikomiruActivity_nativeInsets<'l>(
    _env: EnvUnowned<'l>,
    _class: JClass<'l>,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
) {
    let new = Some([left, top, right, bottom]);
    let mut insets = INSETS.lock().unwrap_or_else(PoisonError::into_inner);
    if *insets != new {
        *insets = new;
        drop(insets);
        send(Event::Insets);
    }
}

// SAFETY: as the exports above.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_kvasfan_nikomiru_NikomiruActivity_nativeDensity<'l>(
    _env: EnvUnowned<'l>,
    _class: JClass<'l>,
    dpi: jint,
) {
    if DENSITY.swap(dpi, Ordering::Relaxed) != dpi {
        send(Event::Insets);
    }
}

/// Runs `act`, whose failure is only logged.
fn ask(what: &str, act: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> jni::errors::Result<()>) {
    if let Err(e) = with_activity(act) {
        tracing::warn!("{what}: {e}");
    }
}

/// A string of Java's, `None` for null.
fn string(env: &mut Env<'_>, object: JObject<'_>) -> jni::errors::Result<Option<String>> {
    if object.is_null() {
        return Ok(None);
    }
    let text = env.cast_local::<JString>(object)?;
    Ok(Some(text.try_to_string(env)?))
}

/// The user's language as `LANG` has it (`it_IT`).
pub fn language() -> Option<String> {
    with_activity(|env, activity| {
        let class = env.get_object_class(activity)?;
        let text = env
            .call_static_method(
                &class,
                jni_str!("language"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        string(env, text)
    })
    .ok()
    .flatten()
}

/// Whether the system is dark; `None` when it cannot be asked.
pub fn is_dark() -> Option<bool> {
    with_activity(|env, activity| {
        env.call_method(activity, jni_str!("isDark"), jni_sig!("()Z"), &[])?
            .z()
    })
    .ok()
}

/// Shows or hides the on-screen keyboard.
pub fn keyboard(show: bool, password: bool) {
    ask("the keyboard", |env, activity| {
        env.call_method(
            activity,
            jni_str!("keyboard"),
            jni_sig!("(ZZ)V"),
            &[JValue::Bool(show), JValue::Bool(password)],
        )?;
        Ok(())
    });
}

/// The clipboard's text.
pub fn clipboard() -> Option<String> {
    with_activity(|env, activity| {
        let text = env
            .call_method(
                activity,
                jni_str!("clipboard"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        string(env, text)
    })
    .unwrap_or_else(|e| {
        tracing::warn!("reading the clipboard: {e}");
        None
    })
}

/// Puts `text` in the clipboard.
pub fn copy(text: &str) {
    ask("copying", |env, activity| {
        let text = env.new_string(text)?;
        env.call_method(
            activity,
            jni_str!("copy"),
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&text)],
        )?;
        Ok(())
    });
}

/// Hides or shows the system bars; `wide` turns a full screen on its side.
pub fn fullscreen(on: bool, wide: bool) {
    ask("the full screen", |env, activity| {
        env.call_method(
            activity,
            jni_str!("fullscreen"),
            jni_sig!("(ZZ)V"),
            &[JValue::Bool(on), JValue::Bool(wide)],
        )?;
        Ok(())
    });
}

/// Makes the icons of the system bars dark, over a bright page, or light.
pub fn bright(on: bool) {
    ask("the bars' icons", |env, activity| {
        env.call_method(
            activity,
            jni_str!("bright"),
            jni_sig!("(Z)V"),
            &[JValue::Bool(on)],
        )?;
        Ok(())
    });
}

/// Leaves the app for the one before it, as back does on a first page.
pub fn leave() {
    ask("leaving", |env, activity| {
        env.call_method(
            activity,
            jni_str!("moveTaskToBack"),
            jni_sig!("(Z)Z"),
            &[JValue::Bool(true)],
        )?;
        Ok(())
    });
}

/// Whether the microphone may be used; if not, Android asks the user now.
pub fn microphone() -> bool {
    with_activity(|env, activity| {
        env.call_method(activity, jni_str!("microphone"), jni_sig!("()Z"), &[])?
            .z()
    })
    .unwrap_or(false)
}

/// Records `ms` of the microphone into `path` as raw 16 kHz mono samples of
/// 16 bits, until the file `stop` exists. Returns when it ends.
pub fn record(path: &Path, ms: i32, stop: &Path) -> Result<(), String> {
    let failed = with_activity(|env, activity| {
        let path = env.new_string(path.to_string_lossy())?;
        let stop = env.new_string(stop.to_string_lossy())?;
        let failed = env
            .call_method(
                activity,
                jni_str!("record"),
                jni_sig!("(Ljava/lang/String;ILjava/lang/String;)Ljava/lang/String;"),
                &[
                    JValue::Object(&path),
                    JValue::Int(ms),
                    JValue::Object(&stop),
                ],
            )?
            .l()?;
        string(env, failed)
    })?;
    match failed {
        Some(reason) => Err(reason),
        None => Ok(()),
    }
}
