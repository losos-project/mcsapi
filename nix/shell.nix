# The dev shell: the workspace's libraries, and the tools CI and the Node
# addon need.
{
  pkgs,
  craneLib,
  commonArgs,
  # cargo losos-rules (losos-project/common).
  lososRules,
  # The dependency build whose inputs the shell takes.
  deps,
}:
craneLib.devShell {
  inherit (commonArgs) LD_LIBRARY_PATH;
  # Not VK_DRIVER_FILES itself: a developer's own GPU stays in use, and
  # .github/cargo passes this on to CI's runners, which have none.
  SOFTWARE_VULKAN = commonArgs.VK_DRIVER_FILES;
  # nixpkgs' rustc has no llvm-tools component, so a cargo-llvm-cov
  # of one's own uses the LLVM rustc was built with instead.
  LLVM_COV = "${pkgs.rustc.llvmPackages.llvm}/bin/llvm-cov";
  LLVM_PROFDATA = "${pkgs.rustc.llvmPackages.llvm}/bin/llvm-profdata";
  inputsFrom = [ deps ];
  packages = with pkgs; [
    rust-analyzer
    bun # nix/check-code.ts and bindings/node
    lososRules
    # No cargo-llvm-cov: with nixpkgs' rustc 1.99, a test binary
    # built with -C instrument-coverage crashes (SIGSEGV) as it
    # writes its profile, so the package fails its own tests and
    # took this shell down with it. The Coverage job in CI measures
    # with rustup's toolchain instead.
    cargo-audit
    bacon
    # bindings/node
    nodejs_22
  ];
}
