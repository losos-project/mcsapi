//! The state a session starts with, and the globals it offers.

use std::{collections::HashMap, time::Instant};

use smithay::{
    desktop::PopupManager,
    reexports::{
        calloop::{LoopHandle, LoopSignal},
        wayland_server::DisplayHandle,
    },
};

#[cfg(feature = "kms")]
use smithay::wayland::dmabuf::DmabufState;

use super::{
    Host,
    access::Access,
    automation, clipboard,
    commands::AgentWork,
    cursor, displays, enhanced_assistance,
    globals::Globals,
    graphics::Graphics,
    hints, input,
    last_frame::LastFrame,
    layer_shell, lock,
    panels::Panels,
    repaint::{Redraw, Repaint},
    responding,
    routing::Routing,
    run::Setup,
    security,
    sharing::Sharing,
    timing, toplevel,
};
use crate::frames::FrameStats;
use mcsapi_protocols::{
    bus_menu::BusMenus, capture::Captures, effects::BackgroundEffects, foreign::Foreign,
    global_menu::GlobalMenus, input_method::InputMethod, output_config::OutputConfig,
    text_input::TextInputs, workspaces::Workspaces,
};
use mcsapi_shell::{
    Shell,
    enhanced_assistance::{AgentCursorState, HitRegions, KillSwitch},
};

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
    ) -> Self {
        #[cfg(feature = "kms")]
        let mut dmabuf_state = DmabufState::new();
        #[cfg(feature = "kms")]
        let (dmabuf_global, syncobj_state) =
            dmabuf::offer::<S>(dh, &mut dmabuf_state, &setup.backend);

        if setup.bus_menus {
            BusMenus::offer::<Self>(dh);
        }
        let globals = Globals::new(dh, setup.seat_state);
        let canvases = Repaint::default();
        Self {
            start: Instant::now(),
            display: dh.clone(),
            signal,
            socket_name: setup.socket_name,
            clipboard: clipboard::Clipboard::new(handle.clone()),
            #[cfg(feature = "kms")]
            dmabuf_state,
            #[cfg(feature = "kms")]
            dmabuf_global,
            #[cfg(feature = "kms")]
            syncobj_state,
            loop_handle: handle.clone(),
            automation: automation::Automation::new::<S>(dh, &globals.primary_selection),
            globals,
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
            global_menus: GlobalMenus::new::<Self>(dh),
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
            popups: PopupManager::default(),
            seat: setup.seat,
            keymap: setup.keymap,
            space: setup.space,
            displays: displays::Displays::new(setup.backend.size()),
            output: setup.output,
            backend: setup.backend,
            last_frame: LastFrame::default(),
            graphics: Graphics::default(),
            sharing: Sharing::default(),
            #[cfg(feature = "gpui")]
            gpui: setup.gpui,
            enhanced_assistance: enhanced_assistance::Session {
                #[cfg(feature = "gpui")]
                overlay: setup.enhanced_assistance_overlay,
                active: false,
                hit_regions: HitRegions::default(),
                pill: enhanced_assistance::Pill::default(),
                takeover: enhanced_assistance::Takeover::default(),
                cursor: AgentCursorState::default(),
                kill_switch: KillSwitch::new(setup.enhanced_assistance_hotkey),
            },
            vrr: setup.vrr,
            refresh_mhz: setup.refresh_mhz,
            timing_checked: None,
            frames: FrameStats::default(),
            shell: setup.shell,
            windows: HashMap::new(),
            unmanaged: Vec::new(),
            waiting: Vec::new(),
            keyboard_focus: None,
            chrome: canvases.canvas(),
            decorations: canvases.canvas(),
            redraw: Redraw {
                canvases,
                dirty: true,
                ..Redraw::default()
            },
            chrome_events: Vec::new(),
            access: Access {
                chrome: None,
                merger: setup.merger,
                #[cfg(feature = "atspi")]
                atspi: None,
            },
            agent: AgentWork::default(),
            pointer: (0.0, 0.0).into(),
            routing: Routing::default(),
            children: Vec::new(),
            panels: Panels::default(),
            keyboard_surface: None,
        }
    }
}
