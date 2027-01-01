//! `ext_image_copy_capture_manager_v1`: capture sessions, and the buffers
//! each is told to bring.

use std::sync::{Mutex, PoisonError, atomic::AtomicBool};

use mcsapi_nearest::Nearest as _;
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
    CaptureHandler, Captures, Source, dmabuf::DmabufTargets, frame::ExtFrameData, shm::FORMATS,
};

/// An ext capture session's settings and the size it last announced.
pub struct SessionData {
    pub(super) source: Source,
    pub(super) cursor: bool,
    pub(super) size: Mutex<Option<(i32, i32)>>,
}

impl Captures {
    /// The size a session's buffers must have, which for a window not on
    /// screen is the size it last had.
    fn session_size<D: CaptureHandler>(
        host: &D,
        session: &ExtImageCopyCaptureSessionV1,
    ) -> Option<(i32, i32)> {
        let data = session.data::<SessionData>()?;
        let last = *data.size.lock().unwrap_or_else(PoisonError::into_inner);
        match &data.source {
            Source::Window(id) if !host.has_window(*id) => None,
            source => source.rect(host).map(|r| (r.size.w, r.size.h)).or(last),
        }
    }

    /// Tells sessions about new sizes, and stops those whose window is
    /// gone; called after every change.
    pub fn update_sessions<D: CaptureHandler>(host: &mut D) {
        let sessions = std::mem::take(&mut host.captures().sessions);
        let mut alive = Vec::with_capacity(sessions.len());
        for session in sessions {
            let Some(data) = session.data::<SessionData>() else {
                continue;
            };
            match Self::session_size(host, &session) {
                None if !matches!(data.source, Source::Output(_)) => {
                    session.stopped();
                    continue;
                }
                None => {}
                Some(size) => {
                    let mut last = data.size.lock().unwrap_or_else(PoisonError::into_inner);
                    if *last != Some(size) {
                        *last = Some(size);
                        send_constraints(&session, size, host.captures().dmabuf_targets());
                    }
                }
            }
            alive.push(session);
        }
        host.captures().sessions = alive;
    }
}

/// Sends a session what its buffers must be.
fn send_constraints(
    session: &ExtImageCopyCaptureSessionV1,
    (w, h): (i32, i32),
    dmabuf: Option<&DmabufTargets>,
) {
    session.buffer_size(w.max(1).nearest(), h.max(1).nearest());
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

impl<D: CaptureHandler> GlobalDispatch<ExtImageCopyCaptureManagerV1, (), D> for Captures {
    fn bind(
        _host: &mut D,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ExtImageCopyCaptureManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        D::trusted(&client)
    }
}

impl<D: CaptureHandler> Dispatch<ExtImageCopyCaptureManagerV1, (), D> for Captures {
    fn request(
        host: &mut D,
        _client: &Client,
        manager: &ExtImageCopyCaptureManagerV1,
        request: ext_image_copy_capture_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        match request {
            ext_image_copy_capture_manager_v1::Request::CreateSession {
                session,
                source,
                options,
            } => {
                let cursor = if let Ok(options) = options.into_result() {
                    options.contains(Options::PaintCursors)
                } else {
                    manager.post_error(
                        ext_image_copy_capture_manager_v1::Error::InvalidOption,
                        "unknown option",
                    );
                    return;
                };
                let source = source.data::<Source>().cloned().unwrap_or(Source::Gone);
                let session = data_init.init(
                    session,
                    SessionData {
                        source,
                        cursor,
                        size: Mutex::new(None),
                    },
                );
                host.captures().sessions.push(session);
                Self::update_sessions(host);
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

impl<D: CaptureHandler> Dispatch<ExtImageCopyCaptureSessionV1, SessionData, D> for Captures {
    fn request(
        _host: &mut D,
        _client: &Client,
        session: &ExtImageCopyCaptureSessionV1,
        request: ext_image_copy_capture_session_v1::Request,
        _data: &SessionData,
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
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
        host: &mut D,
        _client: ClientId,
        session: &ExtImageCopyCaptureSessionV1,
        _data: &SessionData,
    ) {
        host.captures().sessions.retain(|s| s != session);
    }
}
