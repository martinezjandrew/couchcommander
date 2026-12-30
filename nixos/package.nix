# The hub and the remote
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "couchcommander";
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../hub
      ../remote
      ../shared
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;
  meta.platforms = [ "x86_64-linux" ];
}
