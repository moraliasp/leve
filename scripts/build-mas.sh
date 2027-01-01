#!/usr/bin/env bash
# Pacote da Mac App Store (feature `mas`, App Sandbox). Passo a passo em docs/mac-app-store.md.
#   scripts/build-mas.sh --teste    app só desta máquina, assinatura ad hoc e identificador próprio, para
#                                   provar o sandbox sem tocar nos dados do Leve instalado
#   scripts/build-mas.sh            .pkg universal assinado; não envia nada
#   scripts/build-mas.sh --enviar   o mesmo, enviado ao App Store Connect (TestFlight, não a revisão)
set -euo pipefail
cd "$(dirname "$0")/.."

case "${1:-}" in "" | --teste | --enviar) ;; *) echo "opção desconhecida: $1" >&2; exit 2 ;; esac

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

DEST=export
[ "${1:-}" = "--enviar" ] && DEST=upload

# O Xcode assina com os certificados de distribuição gerenciados pela Apple (conta em Settings › Accounts)
# e cria ou renova o perfil sozinho: nenhum certificado de distribuição precisa estar nas Chaves.
DEV_ID="$(security find-identity -v -p codesigning | sed -nE 's/.*"(Apple Development: .*)"/\1/p' | head -1)"
[ -n "$DEV_ID" ] || { echo "falta o certificado Apple Development nas Chaves (Xcode › Settings › Accounts)" >&2; exit 1; }
TEAM="$(/usr/libexec/PlistBuddy -c 'Print :com.apple.developer.team-identifier' "$ENTITLEMENTS")"

# A loja recusa número de build repetido: a data (UTC) sempre cresce.
BUILD="$(date -u +%Y%m%d.%H%M)"
build --no-sign --target universal-apple-darwin --config "{\"bundle\":{\"macOS\":{\"bundleVersion\":\"$BUILD\"}}}"
OUT="$TARGET_DIR/universal-apple-darwin/release/bundle/macos"
APP="$OUT/Leve.app"
VERSION="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$APP/Contents/Info.plist")"
for arch in arm64 x86_64; do
  lipo -archs "$APP/Contents/MacOS/leve" | grep -qw "$arch" || { echo "falta $arch no binário" >&2; exit 1; }
done

# Assinatura provisória, só para levar os entitlements: a exportação troca pela de distribuição.
xattr -cr "$APP"
codesign --force --options runtime --sign "$DEV_ID" --entitlements "$ENTITLEMENTS" "$APP"

ARCHIVE="$WORK/Leve.xcarchive"
mkdir -p "$ARCHIVE/Products/Applications"
cp -R "$APP" "$ARCHIVE/Products/Applications/"
cat > "$ARCHIVE/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>ApplicationProperties</key><dict>
<key>ApplicationPath</key><string>Applications/Leve.app</string>
<key>Architectures</key><array><string>x86_64</string><string>arm64</string></array>
<key>CFBundleIdentifier</key><string>br.com.moralia.leve</string>
<key>CFBundleShortVersionString</key><string>$VERSION</string>
<key>CFBundleVersion</key><string>$BUILD</string>
<key>SigningIdentity</key><string>$DEV_ID</string>
<key>Team</key><string>$TEAM</string>
</dict>
<key>ArchiveVersion</key><integer>2</integer>
<key>CreationDate</key><date>$(date -u +%Y-%m-%dT%H:%M:%SZ)</date>
<key>Name</key><string>Leve</string>
<key>SchemeName</key><string>Leve</string>
</dict></plist>
PLIST
cat > "$WORK/export.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>method</key><string>app-store-connect</string>
<key>destination</key><string>$DEST</string>
<key>signingStyle</key><string>automatic</string>
<key>teamID</key><string>$TEAM</string>
<key>manageAppVersionAndBuildNumber</key><false/>
</dict></plist>
PLIST
PKGS="$OUT/loja-$BUILD"
xcodebuild -exportArchive -archivePath "$ARCHIVE" -exportPath "$PKGS" \
  -exportOptionsPlist "$WORK/export.plist" -allowProvisioningUpdates
if [ "$DEST" = upload ]; then
  echo "enviado: Leve $VERSION ($BUILD)"
else
  pkgutil --check-signature "$PKGS"/*.pkg
  ls "$PKGS"/*.pkg
fi
