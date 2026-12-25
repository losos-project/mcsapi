//! `ext_image_copy_capture_manager_v1`: capture sessions, and the buffers
//! each is told to bring.

use std::sync::{Mutex, atomic::AtomicBool};

use smithay::reexports::{
    wayland_protocols::ext::image_copy_capture::v1::server::{
        ext_image_copy_capture_manager_v1::{self, ExtImageCopyCaptureManagerV1, Options},
        ext_image_copy_capture_session_v1::{self, ExtImageCopyCaptureSessionV1},
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, backend::ClientId,
    },
};

use super::{
    super::{Host, security::unsandboxed},
    Source,
    dmabuf::DmabufTargets,
    frame::ExtFrameData,
    shm::FORMATS,
};
use crate::Shell;

/// An ext capture session's settings and the size it last announced.
pub(super) struct SessionData {
    pub(super) source: Source,
    pub(super) cursor: bool,
    pub(super) size: Mutex<Option<(i32, i32)>>,
}

impl<S: Shell + 'static> Host<S> {
    /// The size a session's buffers must have, which for a window not on
    /// screen is the size it last had.
    fn session_size(&self, session: &ExtImageCopyCaptureSessionV1) -> Option<(i32, i32)> {
        let data = session.data::<SessionData>()?;
        let last = *data.size.lock().unwrap_or_else(|e| e.into_inner());
        match data.source {
            Source::Window(id) if !self.windows.contains_key(&id) => None,
            source => self
                .capture_rect(source)
                .map(|r| (r.size.w, r.size.h))
                .or(last),
        }
    }

    /// Tells sessions about new sizes, and stops those whose window is
    /// gone; called after every change.
    pub(in crate::host) fn update_capture_sessions(&mut self) {
        let sessions = std::mem::take(&mut self.screen_capture.sessions);
        let mut alive = Vec::with_capacity(sessions.len());
        for session in sessions {
            let Some(data) = session.data::<SessionData>() else {
                continue;
            };
            match self.session_size(&session) {
                None if !matches!(data.source, Source::Output) => {
                    session.stopped();
                    continue;
                }
                None => {}
                Some(size) => {
                    let mut last = data.size.lock().unwrap_or_else(|e| e.into_inner());
                    if *last != Some(size) {
                        *last = Some(size);
                        send_constraints(&session, size, self.screen_capture.dmabuf_targets());
                    }
                }
            }
            alive.push(session);
        }
        self.screen_capture.sessions = alive;
    }
}

/// Sends a session what its buffers must be.
fn send_constraints(
    session: &ExtImageCopyCaptureSessionV1,
    (w, h): (i32, i32),
    dmabuf: Option<&DmabufTargets>,
) {
    session.buffer_size(w.max(1) as u32, h.max(1) as u32);
    for format in FORMATS {
        session.shm_format(format);
    }
    if let Some(targets) = dmabuf {
        session.dmabuf_device(targets.device.to_ne_bytes().to_vec());
        for (code, modifiers) in &targets.formats {
            let modifiers = modifiers
                .iter()
                .flat_map(|m| u64::from(*m).to_ne_bytes())
                .collect();
            session.dmabuf_format(*code as u32, modifiers);
        }
    }
    session.done();
}

impl<S: Shell + 'static> GlobalDispatch<ExtImageCopyCaptureManagerV1, ()> for Host<S> {
    fn bind(
        _host: &mut Self,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ExtImageCopyCaptureManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ExtImageCopyCaptureManagerV1, ()> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        manager: &ExtImageCopyCaptureManagerV1,
        request: ext_image_copy_capture_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            ext_image_copy_capture_manager_v1::Request::CreateSession {
                session,
                source,
                options,
            } => {
                let cursor = match options.into_result() {
                    Ok(options) => options.contains(Options::PaintCursors),
                    Err(_) => {
                        manager.post_error(
                            ext_image_copy_capture_manager_v1::Error::InvalidOption,
                            "unknown option",
                        );
                        return;
                    }
                };
                let source = source.data::<Source>().copied().unwrap_or(Source::Gone);
                let session = data_init.init(
                    session,
                    SessionData {
                        source,
                        cursor,
                        size: Mutex::new(None),
                    },
                );
                host.screen_capture.sessions.push(session);
                host.update_capture_sessions();
            }
            // Cursor images are drawn into the frame when asked for, not
            // offered on their own.
            ext_image_copy_capture_manager_v1::Request::CreatePointerCursorSession {
                session,
                ..
            } => {
                data_init.init(session, ());
            }
            _ => {}
        }
    }
}

impl<S: Shell + 'static> Dispatch<ExtImageCopyCaptureSessionV1, SessionData> for Host<S> {
    fn request(
        _host: &mut Self,
        _client: &Client,
        session: &ExtImageCopyCaptureSessionV1,
        request: ext_image_copy_capture_session_v1::Request,
        _data: &SessionData,
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        if let ext_image_copy_capture_session_v1::Request::CreateFrame { frame } = request {
            data_init.init(
                frame,
                ExtFrameData {
                    session: session.clone(),
                    buffer: Mutex::new(None),
                    captured: AtomicBool::new(false),
                },
            );
        }
    }

    fn destroyed(
        host: &mut Self,
        _client: ClientId,
        session: &ExtImageCopyCaptureSessionV1,
        _data: &SessionData,
    ) {
        host.screen_capture.sessions.retain(|s| s != session);
    }
}
