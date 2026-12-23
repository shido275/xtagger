import { registerPlugin } from '@capacitor/core';

export interface EngineStartResult {
    port: number;
    url: string;
    musicDir?: string;
}

export interface EngineStorageStatus {
    granted: boolean;
}

export interface XTaggerEnginePlugin {
    // Starts the built-in engine on 127.0.0.1 in the app process (standalone mode)
    start(): Promise<EngineStartResult>;
    // Android: can the app read and write music files in shared storage?
    storageStatus(): Promise<EngineStorageStatus>;
    // Android: opens the system screen for file access
    requestStorage(): Promise<void>;
    // Opens an http(s) link in the system browser
    openUrl(options: { url: string }): Promise<void>;
}

// Native bridge to the built-in Rust engine.
// Android: XTaggerEnginePlugin.java. iOS: XTaggerEnginePlugin in SceneDelegate.swift.
const XTaggerEngine = registerPlugin<XTaggerEnginePlugin>('XTaggerEngine');

export default XTaggerEngine;
