{
  description = "Couch Commander, and Couch OS, which runs it";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      couch = pkgs.callPackage ./package.nix { };
      settings = import ./settings.nix;
      # A number that goes up with every commit, so Firefox notices a new add-on
      build = toString ((self.lastModified or 0) / 60);

      miniPc = nixpkgs.lib.nixosSystem {
        specialArgs = { inherit couch settings build; };
        modules = [
          ./mini-pc.nix
          ./tv.nix
          ./updates.nix
          ./extras.nix
        ];
      };
      testVm = miniPc.extendModules { modules = [ ./test-vm.nix ]; };
    in
    {
      nixosConfigurations.mini-pc = miniPc;

      # The USB stick. It carries the finished mini PC system, so installing
      # needs no internet.
      nixosConfigurations.usb = nixpkgs.lib.nixosSystem {
        specialArgs = { inherit settings miniPc; };
        modules = [ ./usb.nix ];
      };

      packages.${system} = {
        default = couch;
        mini-pc = miniPc.config.system.build.toplevel;
        test-vm = testVm.config.system.build.vm;
        novnc = pkgs.novnc;
        usb = self.nixosConfigurations.usb.config.system.build.isoImage;
      };
    };
}
