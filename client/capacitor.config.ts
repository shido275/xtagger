import type { CapacitorConfig } from '@capacitor/cli';

// The Android and iOS app is a Capacitor shell around the same XTagger web UI.
// It connects to an XTagger server on the local network (the desktop app or
// `xtagger-cli server`), because file tagging runs on the computer.
const config: CapacitorConfig = {
  appId: 'io.github.shido275.xtagger',
  appName: 'XTagger',
  webDir: 'dist',
  server: {
    // http://localhost keeps the origin clear of mixed-content blocks, so the
    // WebView can open ws:// and http:// connections to the server on the LAN.
    androidScheme: 'http',
    cleartext: true,
  },
  android: {
    backgroundColor: '#121212',
  },
};

export default config;
