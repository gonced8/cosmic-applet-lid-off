#!/usr/bin/env bash
# Compila e instala o applet para o utilizador atual (~/.local).
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release

install -Dm755 target/release/cosmic-applet-lid-off "$HOME/.local/bin/cosmic-applet-lid-off"
install -Dm644 data/icons/*.svg -t "$HOME/.local/share/icons/hicolor/scalable/apps/"
mkdir -p "$HOME/.local/share/applications"
sed "s|^Exec=.*|Exec=$HOME/.local/bin/cosmic-applet-lid-off|" \
    data/dev.local.CosmicAppletLidOff.desktop \
    > "$HOME/.local/share/applications/dev.local.CosmicAppletLidOff.desktop"
gtk-update-icon-cache -f "$HOME/.local/share/icons/hicolor" 2>/dev/null || true

echo "Instalado. Adiciona o applet \"Lid Off\" em Definições → Ambiente de trabalho → Painel → Configurar applets."
