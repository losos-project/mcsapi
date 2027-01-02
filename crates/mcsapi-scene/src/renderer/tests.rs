use super::*;

#[test]
fn the_renderer_is_named_by_its_variable_and_both_is_the_default() {
    assert_eq!(Renderer::default(), Renderer::Both);
    assert_eq!(Renderer::parse(None), None);
    assert_eq!(Renderer::parse(Some("")), None);
    assert_eq!(Renderer::parse(Some("cpu")), Some(Renderer::Software));
    assert_eq!(Renderer::parse(Some("llvmpipe")), Some(Renderer::Software));
    assert_eq!(Renderer::parse(Some("both")), Some(Renderer::Both));
    assert_eq!(Renderer::parse(Some("gpu")), Some(Renderer::Gpu));
    assert_eq!(Renderer::parse(Some(" hardware\n")), Some(Renderer::Gpu));
    assert_eq!(Renderer::parse(Some("vulkan")), None);
}

#[test]
fn only_the_gpu_changes_nothing_in_what_a_program_draws_with() {
    assert_eq!(Renderer::Gpu.environment().count(), 0);
    let software: Vec<_> = Renderer::Software.environment().collect();
    assert!(software.contains(&("LIBGL_ALWAYS_SOFTWARE", "1".into())));
    let both: Vec<_> = Renderer::Both.environment().collect();
    assert_eq!(both, software);
    assert!(software.contains(&("VK_LOADER_DRIVERS_SELECT", "lvp_icd*".into())));
}

#[test]
fn the_variables_are_put_back_after_loading() {
    let select = || std::env::var("VK_LOADER_DRIVERS_SELECT").ok();
    let before = select();
    assert_eq!(Renderer::Gpu.loading(select), Ok(before.clone()));
    if let Ok(during) = Renderer::Software.loading(select) {
        assert_eq!(during.as_deref(), Some("lvp_icd*"));
    }
    assert_eq!(select(), before);
}

#[test]
fn without_a_gpu_the_processor_draws_all_of_it() {
    assert_eq!(Renderer::Both.otherwise(), Some(Renderer::Software));
    assert_eq!(Renderer::Software.otherwise(), Some(Renderer::Gpu));
    assert_eq!(Renderer::Gpu.otherwise(), None);
}
