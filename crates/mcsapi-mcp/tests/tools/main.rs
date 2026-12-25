//! The tools, called directly and over HTTP.

use mcsapi_mcp::{
    ArrangeRequest, LayoutName, Operation, PlacementSnapshot, Rect, SimulateRequest, arrange,
    simulate,
};
use serde_json::json;

mod http;

const BOUNDS: Rect = Rect {
    x: 0,
    y: 0,
    width: 1920,
    height: 1080,
};

#[test]
fn oversized_requests_are_refused() {
    let many = mcsapi_mcp::MAX_ITEMS + 1;
    // The exact message, so an error from later in the call (a layout out of
    // space, a duplicate ID) cannot pass for the limit.
    let refused = |what: &str| {
        format!(
            "too many {what}: {many}, the limit is {}",
            mcsapi_mcp::MAX_ITEMS
        )
    };
    let error = simulate(&SimulateRequest {
        workspaces: (1..=many as u64).collect(),
        operations: Vec::new(),
        bounds: None,
    })
    .unwrap_err();
    assert_eq!(error, refused("workspaces"));
    let error = simulate(&SimulateRequest {
        workspaces: vec![1],
        operations: vec![Operation::FocusNext; many],
        bounds: None,
    })
    .unwrap_err();
    assert_eq!(error, refused("operations"));
    let error = arrange(&ArrangeRequest {
        layout: LayoutName::Monocle,
        bounds: BOUNDS,
        windows: (1..=many as u64).collect(),
    })
    .unwrap_err();
    assert_eq!(error, refused("windows"));
}

#[test]
fn simulate_replays_operations_on_a_fresh_desktop() {
    let snapshot = simulate(&SimulateRequest {
        workspaces: vec![1, 2],
        operations: vec![
            Operation::Insert { window: 1 },
            Operation::Insert { window: 2 },
            Operation::Insert { window: 3 },
            Operation::FocusPrevious,
            Operation::PromoteFocused,
            Operation::MoveWindow {
                window: 3,
                workspace: 2,
            },
        ],
        bounds: Some(BOUNDS),
    })
    .unwrap();

    assert_eq!(snapshot.active, 1);
    assert_eq!(snapshot.workspaces[0].windows, [2, 1]);
    assert_eq!(snapshot.workspaces[0].focused, Some(2));
    assert_eq!(snapshot.workspaces[1].windows, [3]);
    assert_eq!(
        snapshot.placements.unwrap()[0],
        PlacementSnapshot {
            window: 2,
            geometry: Rect {
                width: 960,
                ..BOUNDS
            },
        }
    );
}

#[test]
fn simulate_is_stateless() {
    let request = SimulateRequest {
        workspaces: vec![1],
        operations: vec![Operation::Insert { window: 1 }],
        bounds: None,
    };
    assert_eq!(simulate(&request), simulate(&request));
}

#[test]
fn simulate_names_the_failing_operation() {
    let error = simulate(&SimulateRequest {
        workspaces: vec![1],
        operations: vec![
            Operation::Insert { window: 1 },
            Operation::Insert { window: 1 },
        ],
        bounds: None,
    })
    .unwrap_err();
    assert!(error.starts_with("operation 1 "), "{error}");
    assert!(error.ends_with("duplicate window: 1"), "{error}");
}

#[test]
fn simulate_rejects_zero_and_missing_workspaces() {
    let zero = SimulateRequest {
        workspaces: vec![0],
        operations: vec![],
        bounds: None,
    };
    assert!(simulate(&zero).is_err());
    let none = SimulateRequest {
        workspaces: vec![],
        ..zero
    };
    assert_eq!(
        simulate(&none).unwrap_err(),
        "at least one workspace is required"
    );
}

#[test]
fn operations_deserialize_from_tagged_json() {
    let request: SimulateRequest = serde_json::from_value(json!({
        "workspaces": [1],
        "operations": [
            {"op": "insert", "window": 4},
            {"op": "set_layout", "layout": "monocle"},
            {"op": "focus_next"}
        ]
    }))
    .unwrap();
    let snapshot = simulate(&request).unwrap();
    assert_eq!(snapshot.workspaces[0].layout, "monocle");
    assert!(snapshot.placements.is_none());
}

#[test]
fn arrange_monocle_and_tiny_outputs() {
    let monocle = arrange(&ArrangeRequest {
        layout: LayoutName::Monocle,
        bounds: BOUNDS,
        windows: vec![1, 2],
    })
    .unwrap();
    assert!(monocle.placements.iter().all(|p| p.geometry == BOUNDS));

    let tiny = arrange(&ArrangeRequest {
        layout: LayoutName::Tall,
        bounds: Rect { width: 1, ..BOUNDS },
        windows: vec![1, 2],
    });
    assert_eq!(tiny.unwrap_err(), "not enough space for tiled windows");
}
