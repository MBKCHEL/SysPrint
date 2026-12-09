{
  lib,
  stdenv,
  rustPlatform,
  makeWrapper,
  installShellFiles,
  hwdata,
  ...
}:

rustPlatform.buildRustPackage {
  pname = "sysprint";
  version = (lib.importTOML ../Cargo.toml).package.version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../src
      ../assets
      ../completions
      ../Cargo.toml
      ../Cargo.lock
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [
    installShellFiles
  ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [ makeWrapper ];

  postInstall = ''
    installShellCompletion \
      --bash --name sysprint completions/sysprint.bash \
      --zsh --name _sysprint completions/_sysprint \
      --fish --name sysprint.fish completions/sysprint.fish
  ''
  + lib.optionalString stdenv.hostPlatform.isLinux ''
    wrapProgram $out/bin/sysprint \
      --prefix XDG_DATA_DIRS : ${hwdata}/share
  '';

  meta = {
    description = "Fast and lightweight ASCII system information fetch tool";
    homepage = "https://github.com/MBKCHEL/SysPrint";
    license = lib.licenses.gpl3Only;
    platforms = lib.platforms.unix;
    mainProgram = "sysprint";
  };
}
