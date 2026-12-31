#!/usr/bin/env bash
# Pacote da Mac App Store (feature `mas`, App Sandbox). Não envia nada. Passo a passo em
# docs/mac-app-store.md.
#   scripts/build-mas.sh --teste   app só desta máquina, assinatura ad hoc e identificador próprio, para
#                                  provar o sandbox sem tocar nos dados do Leve instalado
#   PERFIL=<arquivo.provisionprofile> scripts/build-mas.sh
#                                  .pkg universal assinado, pronto para o Transporter
set -euo pipefail
cd "$(dirname "$0")/.."

TARGET_DIR="${CARGO_TARGET_DIR:-src-tauri/target}"
ENTITLEMENTS="src-tauri/macos/mas.entitlements"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

build() { pnpm tauri build --bundles app --features mas --config src-tauri/tauri.mas.conf.json "$@"; }

if [ "${1:-}" = "--teste" ]; then
  build --no-sign --config '{"productName":"LeveLoja","identifier":"br.com.moralia.leve.lojateste"}'
  APP="$TARGET_DIR/release/bundle/macos/LeveLoja.app"
  # O macOS encerra app ad hoc que declara identificador de equipe: esses dois só valem com o perfil.
  cp "$ENTITLEMENTS" "$WORK/teste.entitlements"
  for key in com.apple.application-identifier com.apple.developer.team-identifier; do
    /usr/libexec/PlistBuddy -c "Delete :$key" "$WORK/teste.entitlements"
  done
  codesign --force --sign - --entitlements "$WORK/teste.entitlements" "$APP"
  codesign --verify --strict "$APP"
  echo "$APP"
  exit 0
fi

: "${PERFIL:?falta PERFIL, o .provisionprofile \"Mac App Store Connect\" de br.com.moralia.leve}"
[ -f "$PERFIL" ] || { echo "PERFIL não existe: $PERFIL" >&2; exit 1; }

# Nome novo (Apple Distribution) ou antigo (3rd Party Mac Developer) do mesmo tipo de certificado.
identity() { security find-identity -v | sed -nE "s/.*\"(($1): .*)\"/\1/p" | head -1; }
APP_ID="$(identity 'Apple Distribution|3rd Party Mac Developer Application')"
PKG_ID="$(identity 'Mac Installer Distribution|3rd Party Mac Developer Installer')"
[ -n "$APP_ID" ] || { echo "falta o certificado Apple Distribution nas Chaves" >&2; exit 1; }
[ -n "$PKG_ID" ] || { echo "falta o certificado Mac Installer Distribution nas Chaves" >&2; exit 1; }

# O perfil precisa ser deste app: errado, a Apple só recusa depois do envio.
WANT="$(/usr/libexec/PlistBuddy -c 'Print :com.apple.application-identifier' "$ENTITLEMENTS")"
security cms -D -i "$PERFIL" -o "$WORK/perfil.plist"
GOT="$(/usr/libexec/PlistBuddy -c 'Print :Entitlements:com.apple.application-identifier' "$WORK/perfil.plist")"
[ "$GOT" = "$WANT" ] || { echo "perfil é de $GOT, esperado $WANT" >&2; exit 1; }

# A loja recusa número de build repetido: a data (UTC) sempre cresce.
BUILD="$(date -u +%Y%m%d.%H%M)"
build --no-sign --target universal-apple-darwin --config "{\"bundle\":{\"macOS\":{\"bundleVersion\":\"$BUILD\"}}}"
OUT="$TARGET_DIR/universal-apple-darwin/release/bundle/macos"
APP="$OUT/Leve.app"
VERSION="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$APP/Contents/Info.plist")"
PKG="$OUT/Leve-$VERSION-$BUILD.pkg"

cp "$PERFIL" "$APP/Contents/embedded.provisionprofile"
xattr -cr "$APP" # quarentena do perfil baixado: a Apple recusa o pacote com ela
codesign --force --timestamp --options runtime --sign "$APP_ID" --entitlements "$ENTITLEMENTS" "$APP"
codesign --verify --strict --verbose=2 "$APP"
lipo "$APP/Contents/MacOS/leve" -verify_arch arm64 x86_64
productbuild --component "$APP" /Applications --sign "$PKG_ID" "$PKG"
pkgutil --check-signature "$PKG"
echo "$PKG"
