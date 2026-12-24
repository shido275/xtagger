import { Capacitor } from '@capacitor/core';
import { createApp } from 'vue';
import { Quasar, Dialog, Notify } from 'quasar';
import { get1t } from './scripts/onetagger';
import router from './scripts/router';
import iconSet from 'quasar/icon-set/mdi-v6';
import XTaggerEngine from './scripts/engine';
import { clearEngineError, getMode, setEngineError, setLocalUrl, setMusicDir } from './scripts/utils';

// Style
import '@quasar/extras/mdi-v6/mdi-v6.css';
import 'quasar/src/css/index.sass';
import './style/app.scss';

import App from './App.vue';


// Handle WebView events
// @ts-ignore
window.onWebviewEvent = (e) => {
    get1t().onOSMessage(e);
}

// Mobile: start the built-in engine before the UI connects to it.
// Server mode does not need the local engine.
async function startEngineIfNeeded() {
    if (!Capacitor.isNativePlatform()) return;
    if (getMode() === 'server') return;
    clearEngineError();
    // The engine picks a new port each launch, so forget the old address first
    setLocalUrl('');
    try {
        const res = await XTaggerEngine.start();
        setLocalUrl(res.url ?? `http://127.0.0.1:${res.port}`);
        if (res.musicDir) setMusicDir(res.musicDir);
    } catch (e: any) {
        setEngineError(e?.message ? String(e.message) : String(e));
    }
}

async function bootstrap() {
    await startEngineIfNeeded();

    createApp(App)
        .use(router)
        .use(Quasar, {
            plugins: {
                Dialog, Notify
            },
            iconSet
        })
        .mount('#app');
}

bootstrap();
