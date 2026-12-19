{
  description = "Harness library tests: the tests of harness-nexus-library, apart from its code";

  inputs.base.url = "github:LiGoldragon/build-base";

  # Cargo.nix is generated from Cargo.lock by the build base's crate2nix and
  # committed, so evaluation imports no derivation. After editing Cargo.toml
  # or Cargo.lock:
  #   nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs = { self, base }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    extraChecks = { pkgs, toolchain, ... }: {
      fmt = pkgs.runCommand "harness-nexus-library-tests-fmt" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2024 --check $(find ${./src} ${./tests} -name '*.rs')
        touch "$out"
      '';
    };
  };
}
