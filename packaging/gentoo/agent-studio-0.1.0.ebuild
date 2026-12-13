# Copyright 2026 Gentoo Authors
# Distributed under the terms of the Apache License, Version 2.0

EAPI=8

inherit cargo desktop xdg

DESCRIPTION="Universal pixel-art desktop widget for monitoring local AI coding agents"
HOMEPAGE="https://github.com/Cambrith/agent-studio"
SRC_URI="https://github.com/Cambrith/agent-studio/archive/refs/tags/v${PV}.tar.gz -> ${P}.tar.gz"

LICENSE="Apache-2.0"
SLOT="0"
KEYWORDS="~amd64 ~arm64"
IUSE="wayland X"

RDEPEND="
	x11-libs/libxkbcommon
	wayland? ( dev-libs/wayland )
	X? ( x11-libs/libX11 x11-libs/libXcursor )
"
DEPEND="${RDEPEND}"
BDEPEND="virtual/pkgconfig"

src_install() {
	dobin "$(cargo_target_dir)/agent-studio"
	dobin "$(cargo_target_dir)/agent-core-cli"
	domenu packaging/linux/agent-studio.desktop
	newicon -s 128 assets/icons/icon_128.png agent-studio.png
	newicon -s 256 assets/icons/icon_256.png agent-studio.png
	dodoc README.md README.pt-BR.md DESIGN.md
}
