
# WebKitGTK workaround: force X11 backend on NixOS Wayland
# (native Wayland causes CSS pixel values to inflate ~450,000x)
export GDK_BACKEND := "x11"

dev:
  pnpm tauri dev

check:
  cd src-tauri && cargo check