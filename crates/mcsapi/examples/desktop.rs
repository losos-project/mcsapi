use mcsapi::{Desktop, Geometry, WindowId, WorkspaceId};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut desktop = Desktop::new((1..=3).map(|id| WorkspaceId::new(id).unwrap()))?;
    for window in (1..=3).map(|id| WindowId::new(id).unwrap()) {
        desktop.insert(window)?;
    }
    for placement in desktop
        .active()
        .arrange(Geometry::new((0, 0).into(), (1280, 720).into()))?
    {
        println!("window {}: {:?}", placement.window, placement.geometry);
    }
    Ok(())
}
