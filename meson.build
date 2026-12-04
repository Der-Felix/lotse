project('lotse',
  version: '1.2.1',
  meson_version: '>= 1.0',
  license: 'GPL-3.0-or-later',
)

i18n = import('i18n')
gnome = import('gnome')

app_id = 'io.github.der_felix.lotse'
prefix = get_option('prefix')
bindir = prefix / get_option('bindir')
datadir = prefix / get_option('datadir')
localedir = prefix / get_option('localedir')

dependency('gtk4', version: '>= 4.18')
dependency('libadwaita-1', version: '>= 1.7')
dependency('vte-2.91-gtk4', version: '>= 0.78')
dependency('freerdp3', version: '>= 3.15')
dependency('freerdp-client3', version: '>= 3.15')
dependency('winpr3', version: '>= 3.15')
dependency('libsecret-1', version: '>= 0.21')

cargo = find_program('cargo')

subdir('data')
subdir('po')

release = get_option('buildtype') in ['release', 'plain']
cargo_args = [
  'build', '--locked',
  '--manifest-path', meson.project_source_root() / 'Cargo.toml',
  '--target-dir', meson.project_build_root() / 'cargo',
]
if release
  cargo_args += '--release'
endif

custom_target('lotse',
  output: 'lotse',
  console: true,
  build_by_default: true,
  build_always_stale: true,
  install: true,
  install_dir: bindir,
  command: [
    'env', 'LOTSE_LOCALEDIR=' + localedir,
    'sh', '-c', '"$@" && cp "$0" ' + '"@OUTPUT@"',
    meson.project_build_root() / 'cargo' / (release ? 'release' : 'debug') / 'lotse',
    cargo, cargo_args,
  ],
)

gnome.post_install(
  gtk_update_icon_cache: true,
  update_desktop_database: true,
)
