#!/usr/bin/env bash
set -euo pipefail
rm -f "$HOME/.local/bin/cosmic-applet-lid-off" \
      "$HOME/.local/share/applications/dev.local.CosmicAppletLidOff.desktop" \
      "$HOME/.local/share/icons/hicolor/scalable/apps/dev.local.CosmicAppletLidOff."{On,Off}-symbolic.svg
echo "Removido. Retira também o applet do painel nas definições."
