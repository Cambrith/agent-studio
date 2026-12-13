PORTNAME=	agent-studio
DISTVERSIONPREFIX=	v
DISTVERSION=	0.1.0
CATEGORIES=	deskutils devel

MAINTAINER=	cambrith@users.noreply.github.com
COMMENT=	Universal pixel-art desktop widget for monitoring local AI agents
WWW=		https://github.com/Cambrith/agent-studio

LICENSE=	APACHE20
LICENSE_FILE=	${WRKSRC}/LICENSE

LIB_DEPENDS=	libxkbcommon.so:x11/libxkbcommon

USES=		cargo pkgconfig
USE_GITHUB=	yes
GH_ACCOUNT=	Cambrith

PLIST_FILES=	bin/agent-studio \
		bin/agent-core-cli \
		share/applications/agent-studio.desktop

post-install:
	${INSTALL_DATA} ${WRKSRC}/packaging/linux/agent-studio.desktop \
		${STAGEDIR}${PREFIX}/share/applications/agent-studio.desktop

.include <bsd.port.mk>
