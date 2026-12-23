#!/usr/bin/env bash
# Builds the XTagger AppImage from a release build of the desktop binary.
# Run on Ubuntu 22.04 with: libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev
# gobject-introspection libgirepository1.0-dev patchelf. Bundles WebKitGTK and
# its helper processes so the image runs on systems without WebKitGTK 4.1.
#
#   packaging/linux/build-appimage.sh target/release/xtagger release/XTagger-<version>-x86_64.AppImage
set -euo pipefail

BIN="$(realpath "$1")"
OUT="$(mkdir -p "$(dirname "$2")" && realpath "$2")"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DESKTOP="$ROOT/packaging/linux/io.github.shido275.xtagger.desktop"
ICON="$ROOT/client/src/assets/icon.png"
ICON_NAME="io.github.shido275.xtagger.png"
APPRUN="$ROOT/packaging/linux/AppRun"
ARCH="$(uname -m)"
TRIPLET="$ARCH-linux-gnu"
WEBKIT_DIR="/usr/lib/$TRIPLET/webkit2gtk-4.1"

# Pinned, and checked against the digests the projects publish.
LINUXDEPLOY_URL="https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-$ARCH.AppImage"
APPIMAGETOOL_URL="https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-$ARCH.AppImage"
RUNTIME_URL="https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-$ARCH"
PLUGIN_GTK_URL="https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/7a3fbc31a9e5075073ff8790f26effbac5f84453/linuxdeploy-plugin-gtk.sh"
case "$ARCH" in
  x86_64)
    LINUXDEPLOY_SHA256=c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d
    APPIMAGETOOL_SHA256=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
    RUNTIME_SHA256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
    ;;
  *)
    echo "No AppImage tooling pinned for $ARCH" >&2
    exit 1
    ;;
esac

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
TOOLS="$WORK/tools"
APPDIR="$WORK/AppDir"
mkdir -p "$TOOLS"

fetch() {
  curl -fsSL -o "$1" "$2"
  if [ -n "${3:-}" ]; then
    echo "$3  $1" | sha256sum -c --quiet -
  fi
}

echo "==> Fetching the AppImage tools"
fetch "$TOOLS/linuxdeploy" "$LINUXDEPLOY_URL" "$LINUXDEPLOY_SHA256"
fetch "$TOOLS/linuxdeploy-plugin-gtk.sh" "$PLUGIN_GTK_URL"
fetch "$TOOLS/appimagetool" "$APPIMAGETOOL_URL" "$APPIMAGETOOL_SHA256"
fetch "$WORK/runtime" "$RUNTIME_URL" "$RUNTIME_SHA256"
chmod +x "$TOOLS"/*
export PATH="$TOOLS:$PATH"
export APPIMAGE_EXTRACT_AND_RUN=1

echo "==> Staging the AppDir"
install -Dm755 "$BIN" "$APPDIR/usr/bin/xtagger"
for helper in WebKitNetworkProcess WebKitWebProcess WebKitGPUProcess injected-bundle/libwebkit2gtkinjectedbundle.so; do
  if [ -f "$WEBKIT_DIR/$helper" ]; then
    install -Dm755 "$WEBKIT_DIR/$helper" "$APPDIR$WEBKIT_DIR/$helper"
  fi
done
if [ ! -f "$APPDIR$WEBKIT_DIR/injected-bundle/libwebkit2gtkinjectedbundle.so" ]; then
  echo "No WebKitGTK helpers found in $WEBKIT_DIR" >&2
  exit 1
fi
# WebKit's TLS comes from this GIO module; AppRun keeps GIO off the host's.
install -Dm755 "/usr/lib/$TRIPLET/gio/modules/libgiognutls.so" \
  "$APPDIR/usr/lib/gio/modules/libgiognutls.so"

echo "==> Deploying libraries with linuxdeploy"
# linuxdeploy names the installed icon after this file. The name must match the
# Icon= entry of the desktop file, or linuxdeploy stops with "Could not find
# suitable icon".
install -Dm644 "$ICON" "$WORK/$ICON_NAME"
DEPLOY_GTK_VERSION=3 linuxdeploy \
  --appdir "$APPDIR" \
  --executable "$APPDIR/usr/bin/xtagger" \
  --desktop-file "$DESKTOP" \
  --icon-file "$WORK/$ICON_NAME" \
  --custom-apprun "$APPRUN" \
  --library="$APPDIR/usr/lib/gio/modules/libgiognutls.so" \
  --plugin gtk

echo "==> Patching the WebKit helpers"
for helper in "$APPDIR$WEBKIT_DIR"/WebKit*Process; do
  [ -f "$helper" ] && patchelf --set-rpath '$ORIGIN/../..' "$helper"
done
patchelf --set-rpath '$ORIGIN/../../..' "$APPDIR$WEBKIT_DIR/injected-bundle/libwebkit2gtkinjectedbundle.so"
patchelf --set-rpath '$ORIGIN/../..' "$APPDIR/usr/lib/gio/modules/libgiognutls.so"

# The same-length rewrite Tauri uses: WebKit's absolute /usr paths become ././,
# which AppRun resolves inside the image by running from $APPDIR/usr.
find "$APPDIR/usr/lib" -name 'libwebkit*' -exec sed -i -e 's|/usr|././|g' '{}' +

echo "==> Building $OUT"
ARCH="$ARCH" appimagetool --runtime-file "$WORK/runtime" "$APPDIR" "$OUT"
echo "==> Done: $OUT"
