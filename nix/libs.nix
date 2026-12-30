# The libraries the workspace builds and runs against, shared by every check.
{ pkgs }:
{
  # Linked at build time by Smithay (xkbcommon) and GPUI.
  build = with pkgs; [
    libxkbcommon
    wayland
    fontconfig
    freetype
    openssl
    vulkan-loader
    libxcb
    # mcsapi-kms: the display (libgbm through mcsapi-gl), the input devices
    # and the seat.
    libdrm
    libgbm
    libinput
    seatd
    udev
    # mcsapi-hardened-malloc; the cc wrapper's -L and rpath find it.
    graphene-hardened-malloc
  ];

  # dlopen'd at run time by winit, Smithay's EGL renderer and GPUI.
  runtime = with pkgs; [
    libGL
    libxkbcommon
    wayland
    vulkan-loader
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
  ];

  # smithay-gpui's tests draw with GPUI's wgpu renderer, which in a sandbox with
  # no GPU finds Mesa's software Vulkan (lavapipe) by this file.
  softwareVulkan = "${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.${pkgs.stdenv.hostPlatform.parsed.cpu.name}.json";
}
