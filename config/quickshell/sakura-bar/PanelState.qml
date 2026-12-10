pragma Singleton
import QtQuick
import Quickshell

// Which hover panel is open, so opening the next one closes the previous at once.
Singleton { property var active: null }
