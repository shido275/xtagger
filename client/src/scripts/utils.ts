import { Capacitor } from '@capacitor/core';

// True when XTagger runs inside the Capacitor shell (Android or iOS).
const NATIVE = Capacitor.isNativePlatform();

function isNative(): boolean {
    return NATIVE;
}

// Mobile mode: run the engine on this device, or connect to a server on the network.
type NativeMode = 'standalone' | 'server';

function storageGet(key: string): string {
    try {
        return localStorage.getItem(key) ?? '';
    } catch (e) {
        return '';
    }
}

function storageSet(key: string, value: string) {
    try {
        localStorage.setItem(key, value);
    } catch (e) {}
}

// Mode picked in the mobile app. Empty until the user picks one.
function getMode(): NativeMode | '' {
    const mode = storageGet('xtagger.mode');
    return mode === 'standalone' || mode === 'server' ? mode : '';
}

function setMode(mode: NativeMode) {
    storageSet('xtagger.mode', mode);
}

function clearMode() {
    try {
        localStorage.removeItem('xtagger.mode');
    } catch (e) {}
}

// Server address saved by the mobile app. Empty on desktop and browser builds.
function getServerUrl(): string {
    return storageGet('xtagger.serverUrl');
}

// Adds http:// when missing and removes trailing slashes.
function normalizeServerUrl(url: string): string {
    let out = url.trim();
    if (out && !/^https?:\/\//i.test(out)) out = `http://${out}`;
    return out.replace(/\/+$/, '');
}

function setServerUrl(url: string) {
    storageSet('xtagger.serverUrl', normalizeServerUrl(url));
}

// Address of the engine running on this device (standalone mode).
function getLocalUrl(): string {
    return storageGet('xtagger.localUrl');
}

function setLocalUrl(url: string) {
    const clean = url.trim().replace(/\/+$/, '');
    if (clean) {
        storageSet('xtagger.localUrl', clean);
    } else {
        try {
            localStorage.removeItem('xtagger.localUrl');
        } catch (e) {}
    }
}

// Folder the standalone engine starts in (for example Music or Documents).
function getMusicDir(): string {
    return storageGet('xtagger.musicDir');
}

function setMusicDir(dir: string) {
    storageSet('xtagger.musicDir', dir);
}

// Error from the last engine start, if it failed.
function getEngineError(): string {
    return storageGet('xtagger.engineError');
}

function setEngineError(message: string) {
    storageSet('xtagger.engineError', message);
}

function clearEngineError() {
    try {
        localStorage.removeItem('xtagger.engineError');
    } catch (e) {}
}

// Base address the mobile app talks to: the local engine, or the server on the network.
function nativeBaseUrl(): string {
    return getMode() === 'standalone' ? getLocalUrl() : getServerUrl();
}

// Returns the WebSocket server URL (empty on mobile until a mode is set and ready)
function wsUrl(): string {
    if (NATIVE) {
        const base = nativeBaseUrl();
        return base ? `${base.replace(/^http/i, 'ws')}/ws` : '';
    }
    if (import.meta.env.DEV) return `ws://${window.location.hostname}:36913/ws`;
    // Use wss when the page is HTTPS, e.g. behind a reverse proxy or tunnel
    const scheme = window.location.protocol === 'https:' ? 'wss' : 'ws';
    return `${scheme}://${window.location.host}/ws`;
}

// Returns the HTTP server URL
function httpUrl(): string {
    if (NATIVE) return nativeBaseUrl();
    return import.meta.env.DEV ? `http://${window.location.hostname}:36913` : `${window.location.origin}`;
}

// Returns the Spotify redirect URL
function spotifyUrl(): string {
    return `${httpUrl()}/spotify`;
}

// Tag value separators
class Separators {
    id3: string = ', ';
    vorbis?: string;
    mp4: string = ', ';

    constructor(id3?: string, vorbis?: string, mp4?: string) {
        this.id3 = id3??', ';
        this.vorbis = vorbis;
        this.mp4 = mp4??', ';
    }
}

// Frame name in different formats
class FrameName {
    constructor(public id3: string, public vorbis: string, public mp4: string) {}

    // Create new FrameName where the name is same for all formats
    public static same(name: string): FrameName {
        return new FrameName(name, name, name);
    }

    // Create class from JSON
    public static fromJson(json: any): FrameName {
        return Object.assign(FrameName.same(''), json);
    }

    // Get value by audio or tag format
    byFormat(format: string) {
        switch (format) {
            case 'mp3':
            case 'aiff':
            case 'aif':
            case 'id3':
            case 'wav':
                return this.id3;
            case 'flac':
            case 'ogg':
            case 'vorbis':
                return this.vorbis;
            case 'mp4':
            case 'm4a':
                return this.mp4;
            default:
                throw new Error(`Invalid format: ${format}`);
        }
    }
}

// Keybind data
class Keybind {
    ctrl: boolean = false;
    key?: string;
    alt: boolean = false;
    shift: boolean = false;

    // Create class from JSON
    public static fromJson(json: any): Keybind {
        return Object.assign(new Keybind(), json);
    }

    // Check if keybind pressed
    public static check(e: KeyboardEvent, keybind?: Keybind) {
        if (!keybind) return false;
        if (e.code.match(/F\d{1,2}/) || e.code.startsWith('Key') || e.code.startsWith("Digit") || e.code.startsWith("Numpad")) {
            let key = e.code.toLowerCase().replace("key", "").replace("digit", "").replace("numpad", "");
            return (key == keybind.key && 
                e.altKey == keybind.alt && 
                e.shiftKey == keybind.shift && 
                (e.ctrlKey || e.metaKey) == keybind.ctrl);
        }
    }

    // Clear the keybind
    clear() {
        this.ctrl = false;
        this.alt = false;
        this.shift = false;
        this.key = undefined;
    }
}

// Spotify auth data
class Spotify {
    clientId?: string;
    clientSecret?: string;
    authorized: boolean = false;
}

// Playlist data
interface Playlist {
    data?: string;
    format?: string;
    filename?: string;
}

/// Duration from Rust
interface RustDuration {
    secs: number;
    nanos: number;
}

export type { Playlist, RustDuration, NativeMode };
export {
    wsUrl, httpUrl, spotifyUrl, Separators, FrameName, Keybind, Spotify, isNative,
    getMode, setMode, clearMode,
    getServerUrl, setServerUrl, normalizeServerUrl,
    getLocalUrl, setLocalUrl, getMusicDir, setMusicDir,
    getEngineError, setEngineError, clearEngineError,
};