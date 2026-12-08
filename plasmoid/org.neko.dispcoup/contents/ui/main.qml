import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support

PlasmoidItem {
    id: root

    toolTipMainText: "DispCoup"
    toolTipSubText: "DispCoup - rotate display 90 / 180 / 270"

    preferredRepresentation: compactRepresentation

    compactRepresentation: MouseArea {
        id: button
        implicitWidth: 26
        implicitHeight: 26
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor

        onClicked: launcher.connectSource("/bin/sh -c 'exec \"$HOME/.local/bin/dispcoup\"'")

        Canvas {
            id: icon
            anchors.fill: parent
            anchors.margins: 2
            opacity: button.containsMouse ? 1.0 : 0.9

            property color fg: PlasmaCore.Theme.textColor
            property color accent: PlasmaCore.Theme.highlightColor

            onPaint: {
                var ctx = getContext("2d");
                ctx.reset();
                var u = Math.max(1, Math.floor(Math.min(width, height) / 11));
                var w = width, h = height;
                var ox = Math.floor((w - 9 * u) / 2);
                var oy = Math.floor((h - 8 * u) / 2);

                function px(x, y, c) {
                    ctx.fillStyle = c;
                    ctx.fillRect(ox + x * u, oy + y * u, u, u);
                }

                // screen body (pixel monitor)
                for (var x = 0; x < 9; x++) {
                    for (var y = 0; y < 7; y++) {
                        var edge = (x === 0 || x === 8 || y === 0 || y === 6);
                        px(x, y, edge ? fg : accent);
                    }
                }
                // inner dark glass
                for (var x2 = 2; x2 < 7; x2++) {
                    for (var y2 = 2; y2 < 5; y2++) {
                        px(x2, y2, fg);
                    }
                }
                // stand
                px(4, 7, fg);
                px(3, 7, fg);
                px(5, 7, fg);
            }

            Connections {
                target: PlasmaCore.Theme
                function onThemeChanged() { icon.requestPaint(); }
            }
        }
    }

    P5Support.DataSource {
        id: launcher
        engine: "executable"
        connectedSources: []
        onNewData: function (sourceName, data) {
            disconnectSource(sourceName);
        }
    }
}
