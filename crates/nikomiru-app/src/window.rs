// SPDX-License-Identifier: GPL-3.0-only

//! The window and its OpenGL context, and the GL work of each frame around
//! mpv's render (SPECIFICATION §5.2.2, ADR 0006).
//!
//! glutin creates the context with EGL first, also on X11: mpv imports VA-API
//! surfaces only through EGL (zero-copy decoding, §5.2.2 #2); GLX is the
//! fallback. `unsafe` is allowed in this module (ARC-011): glutin's context and
//! surface creation, OpenGL calls, and mpv's render context.

use std::num::NonZeroU32;
use std::sync::Arc;

use glow::HasContext;
use glutin::config::{ConfigTemplateBuilder, GetGlConfig, GlConfig};
use glutin::context::{
    ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext,
    PossiblyCurrentGlContext,
};
use glutin::display::{DisplayApiPreference, GetGlDisplay, GlDisplay};
use glutin::surface::{GlSurface, Surface, SwapInterval, WindowSurface};
use glutin_winit::GlWindow as _;
use nikomiru_player::render::{NativeDisplay, VideoRenderer};
use nikomiru_player::{Player, PlayerError};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle};
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes};

/// The window with its OpenGL surface and context. Fields drop in order: the
/// surface and the context before the window they draw into.
pub struct GlWindow {
    /// None while the app is in the background on Android, where the window's
    /// surface goes away (D-16).
    surface: Option<Surface<WindowSurface>>,
    context: PossiblyCurrentContext,
    /// The OpenGL functions, shared with egui's painter.
    pub gl: Arc<glow::Context>,
    gles: bool,
    /// The window.
    pub window: Window,
}

impl std::fmt::Debug for GlWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlWindow")
            .field("id", &self.window.id())
            .finish_non_exhaustive()
    }
}

/// The display, its configuration and the window, on Linux: the display
/// first (EGL, else GLX), then the window made for its configuration.
#[cfg(target_os = "linux")]
fn display_and_window(
    event_loop: &ActiveEventLoop,
    mut attributes: WindowAttributes,
    token: Option<String>,
) -> Result<(glutin::display::Display, glutin::config::Config, Window), String> {
    use winit::platform::startup_notify::WindowAttributesExtStartupNotify;
    use winit::window::ActivationToken;
    // the Wayland app id and the X11 class: the `.desktop` file's name
    // (APP-002), which a Flatpak names after its id (D-5)
    let app_id = std::env::var("FLATPAK_ID")
        .ok()
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| "nikomiru".to_string());
    attributes = winit::platform::wayland::WindowAttributesExtWayland::with_name(
        attributes, &app_id, "nikomiru",
    );
    attributes =
        winit::platform::x11::WindowAttributesExtX11::with_name(attributes, &app_id, "nikomiru");
    if let Some(token) = token {
        attributes = attributes.with_activation_token(ActivationToken::from_raw(token));
    }
    let raw_display = event_loop
        .display_handle()
        .map_err(|e| format!("display handle: {e}"))?
        .as_raw();
    // EGL first, GLX if there is no EGL (X11 only)
    let preference =
        DisplayApiPreference::EglThenGlx(Box::new(winit::platform::x11::register_xlib_error_hook));
    // SAFETY: the handle is the event loop's display, which outlives this window
    // and its context (they are dropped when the loop exits).
    let display = unsafe { glutin::display::Display::new(raw_display, preference) }
        .map_err(|e| format!("OpenGL display: {e}"))?;
    let config = config_of(&display, None)?;
    let window = glutin_winit::finalize_window(event_loop, attributes, &config)
        .map_err(|e| format!("window: {e}"))?;
    Ok((display, config, window))
}

/// The same on Windows (spike S6): WGL needs the window before the display.
#[cfg(windows)]
fn display_and_window(
    event_loop: &ActiveEventLoop,
    attributes: WindowAttributes,
    _token: Option<String>,
) -> Result<(glutin::display::Display, glutin::config::Config, Window), String> {
    let window = event_loop
        .create_window(attributes)
        .map_err(|e| format!("window: {e}"))?;
    let raw_window = window
        .window_handle()
        .map_err(|e| format!("window handle: {e}"))?
        .as_raw();
    let raw_display = event_loop
        .display_handle()
        .map_err(|e| format!("display handle: {e}"))?
        .as_raw();
    // SAFETY: the handles are the event loop's and this window's, which
    // outlive the display (dropped with the window).
    let display = unsafe {
        glutin::display::Display::new(raw_display, DisplayApiPreference::Wgl(Some(raw_window)))
    }
    .map_err(|e| format!("OpenGL display: {e}"))?;
    let config = config_of(&display, Some(raw_window))?;
    Ok((display, config, window))
}

/// The same on macOS (PORT-007): CGL, whose contexts are OpenGL 4.1 core.
#[cfg(target_os = "macos")]
fn display_and_window(
    event_loop: &ActiveEventLoop,
    attributes: WindowAttributes,
    _token: Option<String>,
) -> Result<(glutin::display::Display, glutin::config::Config, Window), String> {
    let raw_display = event_loop
        .display_handle()
        .map_err(|e| format!("display handle: {e}"))?
        .as_raw();
    // SAFETY: the handle is the event loop's display, which outlives this window
    // and its context.
    let display = unsafe { glutin::display::Display::new(raw_display, DisplayApiPreference::Cgl) }
        .map_err(|e| format!("OpenGL display: {e}"))?;
    let config = config_of(&display, None)?;
    let window = glutin_winit::finalize_window(event_loop, attributes, &config)
        .map_err(|e| format!("window: {e}"))?;
    Ok((display, config, window))
}

/// The same on Android (D-16): EGL only, GLES.
#[cfg(target_os = "android")]
fn display_and_window(
    event_loop: &ActiveEventLoop,
    attributes: WindowAttributes,
    _token: Option<String>,
) -> Result<(glutin::display::Display, glutin::config::Config, Window), String> {
    let raw_display = event_loop
        .display_handle()
        .map_err(|e| format!("display handle: {e}"))?
        .as_raw();
    // SAFETY: the handle is the event loop's display, which outlives this window
    // and its context.
    let display = unsafe { glutin::display::Display::new(raw_display, DisplayApiPreference::Egl) }
        .map_err(|e| format!("OpenGL display: {e}"))?;
    let config = config_of(&display, None)?;
    let window = glutin_winit::finalize_window(event_loop, attributes, &config)
        .map_err(|e| format!("window: {e}"))?;
    Ok((display, config, window))
}

/// The configuration with the fewest samples: egui and mpv need no
/// multisampling.
fn config_of(
    display: &glutin::display::Display,
    window: Option<raw_window_handle::RawWindowHandle>,
) -> Result<glutin::config::Config, String> {
    let mut template = ConfigTemplateBuilder::new()
        .with_depth_size(0)
        .with_stencil_size(0)
        .with_transparency(false);
    // GLES 3 on Android, where mpv draws with it
    #[cfg(target_os = "android")]
    {
        template = template.with_api(glutin::config::Api::GLES3);
    }
    if let Some(window) = window {
        template = template.compatible_with_native_window(window);
    }
    // SAFETY: a template for this display, built above.
    let configs = unsafe { display.find_configs(template.build()) }
        .map_err(|e| format!("OpenGL configuration: {e}"))?;
    configs
        .min_by_key(GlConfig::num_samples)
        .ok_or_else(|| "no OpenGL configuration for this display".to_string())
}

impl GlWindow {
    /// Creates the window, hidden until its first frame, and makes its context
    /// current on this thread. `token` comes from the launcher (startup
    /// notification).
    pub fn new(
        event_loop: &ActiveEventLoop,
        title: &str,
        token: Option<String>,
    ) -> Result<Self, String> {
        let attributes = Window::default_attributes()
            .with_title(title)
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_visible(false);
        let (display, config, window) = display_and_window(event_loop, attributes, token)?;
        let api = match &display {
            #[cfg(target_os = "linux")]
            glutin::display::Display::Egl(_) => "EGL",
            #[cfg(target_os = "linux")]
            glutin::display::Display::Glx(_) => "GLX",
            #[cfg(windows)]
            glutin::display::Display::Wgl(_) => "WGL",
            #[cfg(target_os = "android")]
            glutin::display::Display::Egl(_) => "EGL",
            #[cfg(target_os = "macos")]
            glutin::display::Display::Cgl(_) => "CGL",
        };
        tracing::info!("OpenGL through {api}");
        let raw_window = window
            .window_handle()
            .map_err(|e| format!("window handle: {e}"))?
            .as_raw();
        let desktop = ContextAttributesBuilder::new().build(Some(raw_window));
        let gles = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::Gles(None))
            .build(Some(raw_window));
        // SAFETY: the configuration and the window handle come from the same display.
        let desktop = unsafe { display.create_context(&config, &desktop) };
        let (context, is_gles) = match desktop {
            // EGL on Android gives GLES whatever is asked
            Ok(c) => (c, cfg!(target_os = "android")),
            Err(_) => {
                // SAFETY: as above.
                let gles = unsafe { display.create_context(&config, &gles) };
                (gles.map_err(|e| format!("OpenGL context: {e}"))?, true)
            }
        };
        let surface_attributes = window
            .build_surface_attributes(Default::default())
            .map_err(|e| format!("surface: {e}"))?;
        // SAFETY: the window outlives the surface (field order of `GlWindow`).
        let surface = unsafe { display.create_window_surface(&config, &surface_attributes) }
            .map_err(|e| format!("surface: {e}"))?;
        let context = context
            .make_current(&surface)
            .map_err(|e| format!("making the context current: {e}"))?;
        // vsync: one frame per refresh (the video's timing comes from mpv)
        if let Err(e) = surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::MIN)) {
            tracing::warn!("vsync: {e}");
        }
        // SAFETY: the context is current on this thread; the loader resolves through
        // the same display.
        let gl = unsafe {
            glow::Context::from_loader_function_cstr(|name| display.get_proc_address(name).cast())
        };
        Ok(Self {
            surface: Some(surface),
            context,
            gl: Arc::new(gl),
            gles: is_gles,
            window,
        })
    }

    /// mpv's render context for `player`, drawing into this window. `on_update`
    /// runs on mpv's threads when a frame is due: it must only ask for a redraw.
    pub fn video_renderer(
        &self,
        player: &Player,
        on_update: impl Fn() + Send + Sync + 'static,
    ) -> Result<VideoRenderer, PlayerError> {
        let display = match self.window.display_handle().map(|h| h.as_raw()) {
            Ok(RawDisplayHandle::Wayland(h)) => NativeDisplay::Wayland(h.display.as_ptr()),
            Ok(RawDisplayHandle::Xlib(h)) => h
                .display
                .map_or(NativeDisplay::Unknown, |d| NativeDisplay::X11(d.as_ptr())),
            _ => NativeDisplay::Unknown,
        };
        let gl_display = self.context.display();
        let resolve = Box::new(move |name: &std::ffi::CStr| gl_display.get_proc_address(name));
        // SAFETY: this window's context is current on the UI thread for the whole
        // life of the renderer (`Shell` uses and drops it there, before this window);
        // the display is the window's own; the renderer is dropped before the player
        // shuts down (`main::run`).
        unsafe { VideoRenderer::new(player, display, resolve, on_update) }
    }

    /// Resizes the surface with the window.
    pub fn resize(&self, size: PhysicalSize<u32>) {
        if let (Some(surface), Some(w), Some(h)) = (
            &self.surface,
            NonZeroU32::new(size.width),
            NonZeroU32::new(size.height),
        ) {
            surface.resize(&self.context, w, h);
        }
    }

    /// Whether there is a surface to draw into (not while suspended).
    pub fn drawable(&self) -> bool {
        self.surface.is_some()
    }

    /// The app goes to the background (Android): the surface goes, the
    /// context and what it holds (textures, mpv's render context) stay.
    pub fn suspend(&mut self) {
        if let Err(e) = self.context.make_not_current_in_place() {
            tracing::warn!("releasing the context: {e}");
        }
        self.surface = None;
    }

    /// The app is back: a surface for the window's new native one, with the
    /// context current on it again.
    pub fn resume(&mut self) -> Result<(), String> {
        if self.surface.is_some() {
            return Ok(());
        }
        let attributes = self
            .window
            .build_surface_attributes(Default::default())
            .map_err(|e| format!("surface: {e}"))?;
        let display = self.context.display();
        // SAFETY: the window outlives the surface (field order of `GlWindow`).
        let surface = unsafe { display.create_window_surface(&self.context.config(), &attributes) }
            .map_err(|e| format!("surface: {e}"))?;
        self.context
            .make_current(&surface)
            .map_err(|e| format!("making the context current: {e}"))?;
        self.surface = Some(surface);
        Ok(())
    }

    /// The framebuffer's size in physical pixels.
    pub fn size(&self) -> (i32, i32) {
        let size = self.window.inner_size();
        (
            i32::try_from(size.width).unwrap_or(i32::MAX),
            i32::try_from(size.height).unwrap_or(i32::MAX),
        )
    }

    /// Puts the OpenGL state where mpv expects it before it draws into the
    /// window's framebuffer (`<mpv/render_gl.h>`: blending and scissor off, no
    /// program, vertex array, buffer or texture bound). egui sets its own state
    /// again when it paints.
    pub fn prepare_video(&self) {
        let (w, h) = self.size();
        let gl = &self.gl;
        // SAFETY: the context is current on this thread; plain state calls.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, w, h);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            if !self.gles {
                gl.disable(glow::FRAMEBUFFER_SRGB);
            }
            gl.use_program(None);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }

    /// The pixels of a part of the frame drawn, before it is presented:
    /// `[x, y, width, height]` from the top-left corner (PLY-015).
    pub fn read_pixels(&self, [x, y, width, height]: [i32; 4]) -> nikomiru_ui::screenshot::Pixels {
        let (_, window_height) = self.size();
        let (w, h) = (width.max(0), height.max(0));
        let mut rgba = vec![0u8; w as usize * h as usize * 4];
        // SAFETY: the context is current on this thread, and `rgba` has room
        // for `w`×`h` pixels of four bytes, tightly packed.
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(
                x,
                window_height - y - h,
                w,
                h,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut rgba)),
            );
        }
        nikomiru_ui::screenshot::Pixels {
            width: w as u32,
            height: h as u32,
            rgba,
        }
    }

    /// A black frame, while there is no video to draw.
    pub fn clear(&self) {
        let (w, h) = self.size();
        // SAFETY: the context is current on this thread; plain state calls.
        unsafe {
            self.gl.viewport(0, 0, w, h);
            self.gl.clear_color(0.0, 0.0, 0.0, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
        }
    }

    /// Presents the frame.
    pub fn swap(&self) -> Result<(), String> {
        match &self.surface {
            Some(surface) => surface
                .swap_buffers(&self.context)
                .map_err(|e| format!("swap: {e}")),
            None => Ok(()),
        }
    }
}
