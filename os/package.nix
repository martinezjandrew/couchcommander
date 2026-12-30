# The hub and the remote
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "couchcommander";
  version = (lib.importTOML ../apps/Cargo.toml).workspace.package.version;
  src = lib.fileset.toSource {
    root = ../apps;
    fileset = lib.fileset.unions [
      ../apps/Cargo.toml
      ../apps/Cargo.lock
      ../apps/hub
      ../apps/remote
      ../apps/shared
    ];
  };
  cargoLock.lockFile = ../apps/Cargo.lock;
  meta.platforms = [ "x86_64-linux" ];
}
