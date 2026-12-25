//! The state a session starts with, and the globals it offers.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::Instant,
};

use smithay::{
    desktop::PopupManager,
    reexports::{
        calloop::{LoopHandle, LoopSignal},
        wayland_server::{DisplayHandle, protocol::wl_shm},
    },
    wayland::{
        compositor::CompositorState,
        output::OutputManagerState,
        pointer_gestures::PointerGesturesState,
        selection::{data_device::DataDeviceState, primary_selection::PrimarySelectionState},
        shell::xdg::{XdgShellState, decoration::XdgDecorationState},
        shm::ShmState,
    },
};

#[cfg(feature = "kms")]
use smithay::wayland::dmabuf::DmabufState;

use super::{
    Host, Result, automation, clipboard, cursor, hints, input, layer_shell, lock, repaint,
    responding, run::Setup, security, skydive, timing, toplevel,
};
use crate::frames::FrameStats;
use mcsapi_protocols::{
    capture::Captures, effects::BackgroundEffects, foreign::Foreign, input_method::InputMethod,
    output_config::OutputConfig, text_input::TextInputs, workspaces::Workspaces,
};
use mcsapi_shell::{
    Reserved, Shell,
    skydive::{AgentCursorState, HitRegions, KillSwitch},
};

#[cfg(feature = "gpui")]
use super::gpui;

#[cfg(feature = "kms")]
use super::dmabuf;

impl<S: Shell + 'static> Host<S> {
    /// Offers clients every protocol the session speaks, and starts with
    /// nothing on screen.
    pub(super) fn new(
        setup: Setup<S>,
        dh: &DisplayHandle,
        handle: &LoopHandle<'static, Self>,
        signal: LoopSignal,
    ) -> Result<Self> {
        #[cfg(feature = "kms")]
        let mut dmabuf_state = DmabufState::new();
        #[cfg(feature = "kms")]
        let (dmabuf_global, syncobj_state) =
            dmabuf::offer::<S>(dh, &mut dmabuf_state, &setup.backend);

        let primary_selection_state = PrimarySelectionState::new::<Host<S>>(dh);
        let repaint = repaint::Repaint::default();
        Ok(Self {
            start: Instant::now(),
            display: dh.clone(),
            signal,
            socket_name: setup.socket_name,
            compositor_state: CompositorState::new::<Host<S>>(dh),
            xdg_shell_state: XdgShellState::new::<Host<S>>(dh),
            _xdg_decoration_state: XdgDecorationState::new::<Host<S>>(dh),
            // Beside the two every compositor has, the byte orders screen
            // captures can be written in (`FORMATS` in `mcsapi_protocols::capture`): a client sharing
            // the screen allocates its buffers in whichever it negotiated.
            shm_state: ShmState::new::<Host<S>>(
                dh,
                vec![wl_shm::Format::Xbgr8888, wl_shm::Format::Abgr8888],
            ),
            _output_manager_state: OutputManagerState::new_with_xdg_output::<Host<S>>(dh),
            _pointer_gestures_state: PointerGesturesState::new::<Host<S>>(dh),
            data_device_state: DataDeviceState::new::<Host<S>>(dh),
            clipboard: clipboard::Clipboard::new(handle.clone()),
            #[cfg(feature = "kms")]
            dmabuf_state,
            #[cfg(feature = "kms")]
            dmabuf_global,
            #[cfg(feature = "kms")]
            syncobj_state,
            loop_handle: handle.clone(),
            automation: automation::Automation::new::<S>(dh, &primary_selection_state),
            primary_selection_state,
            _hints: {
                BackgroundEffects::offer::<Self>(dh);
                hints::Hints::new::<S>(dh)
            },
            toplevels: toplevel::Toplevels::new::<S>(dh),
            inputs: input::Inputs::new(dh, handle.clone()),
            cursors: cursor::Cursors::new::<S>(dh),
            layer_shell: layer_shell::LayerShell::new::<S>(dh),
            lock: lock::Lock::new::<S>(dh),
            foreign: Foreign::new::<Self>(dh),
            screen_capture: Captures::new::<Self>(dh),
            workspaces: Workspaces::new::<Self>(dh),
            input_method: InputMethod::new::<Self>(dh),
            timing: timing::Timing::new::<S>(dh),
            output_config: OutputConfig::new::<Self>(dh),
            security: security::Security::new(dh, handle.clone()),
            responding: responding::Responding::default(),
            text_inputs: {
                TextInputs::global::<Self>(dh);
                TextInputs::default()
            },
            seat_state: setup.seat_state,
            popups: PopupManager::default(),
            seat: setup.seat,
            space: setup.space,
            output: setup.output,
            backend: setup.backend,
            scene: None,
            fingerprint: None,
            shown_cursor: None,
            presented: VecDeque::new(),
            gl: None,
            blurrer: None,
            blur_unavailable: false,
            pictures: None,
            #[cfg(feature = "gpui")]
            gpui: setup
                .gpui
                .map(|main| gpui::Layer::start(main, setup.size, handle))
                .transpose()?,
            #[cfg(feature = "gpui")]
            skydive_gpui: setup
                .skydive_overlay
                .map(|app| gpui::Layer::start(app, setup.size, handle))
                .transpose()?,
            skydive_active: false,
            skydive_hit_regions: HitRegions::default(),
            skydive_pill: skydive::Pill::default(),
            skydive_takeover: skydive::Takeover::default(),
            agent_cursor: AgentCursorState::default(),
            kill_switch: KillSwitch::new(setup.skydive_hotkey),
            wants_pictures: false,
            vrr: setup.vrr,
            refresh_mhz: setup.refresh_mhz,
            timing_checked: None,
            frames: FrameStats::default(),
            shell: setup.shell,
            windows: HashMap::new(),
            unmanaged: Vec::new(),
            waiting: Vec::new(),
            keyboard_focus: None,
            chrome: repaint.canvas(),
            decorations: repaint.canvas(),
            painter: None,
            textures: Vec::new(),
            repaint,
            dirty: true,
            moved: false,
            requested: false,
            seen: HashMap::new(),
            chrome_events: Vec::new(),
            chrome_access: None,
            merger: setup.merger,
            #[cfg(feature = "atspi")]
            atspi: None,
            captures: Vec::new(),
            agent_queue: VecDeque::new(),
            settle: 0,
            synthetic: false,
            pointer: (0.0, 0.0).into(),
            human_pointer: (0.0, 0.0).into(),
            route: None,
            buttons: 0,
            cancelled_press: false,
            gesture: None,
            touch: None,
            consumed_keys: HashSet::new(),
            children: Vec::new(),
            runtime: Vec::new(),
            layers: Vec::new(),
            layer_focus: None,
            keyboard_surface: None,
            reserved: Reserved::default(),
        })
    }
}
