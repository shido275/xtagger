<template>
    <div>
        <!-- Mobile: choose standalone (on this device) or a server on first start -->
        <div v-if="showChooser" class="connect-screen row justify-center items-center">
            <q-card class="connect-card bg-dark q-pa-lg">
                <div class="row items-center justify-center q-mb-md">
                    <img src="./assets/icon.png" height="64" />
                    <LogoText class="q-ml-sm"></LogoText>
                </div>
                <div class="text-h6 text-center q-mb-sm">How do you want to use XTagger?</div>
                <div class="text-body2 text-grey-5 q-mb-md">
                    Tag music directly on this device, or connect to XTagger on your computer
                    over the local network.
                </div>
                <q-btn class="full-width q-mb-sm" color="primary" text-color="black" label="Use on this device" @click="chooseStandalone"></q-btn>
                <q-btn class="full-width" outline color="primary" label="Connect to a server" @click="chooseServer"></q-btn>
            </q-card>
        </div>

        <!-- Mobile: server address on first start in server mode -->
        <div v-else-if="needsServer" class="connect-screen row justify-center items-center">
            <q-card class="connect-card bg-dark q-pa-lg">
                <div class="row items-center justify-center q-mb-md">
                    <img src="./assets/icon.png" height="64" />
                    <LogoText class="q-ml-sm"></LogoText>
                </div>
                <div class="text-h6 text-center q-mb-sm">Connect to your XTagger server</div>
                <div class="text-body2 text-grey-5 q-mb-md">
                    Start XTagger on your computer with <code>xtagger --expose</code> (or
                    <code>xtagger-cli server --expose</code>), then enter the computer's address here.
                    Both devices must be on the same network.
                </div>
                <q-input filled v-model="serverInput" label="Server address" placeholder="http://192.168.1.20:36913" @keyup.enter="saveServer" />
                <div v-if="serverError" class="text-negative q-mt-sm">{{ serverError }}</div>
                <q-btn class="full-width q-mt-md" color="primary" text-color="black" label="Connect" @click="saveServer"></q-btn>
                <q-btn class="full-width q-mt-sm" flat label="Use this device instead" @click="backToChooser"></q-btn>
            </q-card>
        </div>

        <!-- Mobile: standalone engine did not start -->
        <div v-else-if="standaloneFailed" class="connect-screen row justify-center items-center">
            <q-card class="connect-card bg-dark q-pa-lg">
                <div class="text-h6 text-center q-mb-sm">The built-in engine did not start</div>
                <div class="text-body2 text-grey-5 q-mb-md">{{ engineError || 'Unknown error' }}</div>
                <q-btn class="full-width q-mb-sm" color="primary" text-color="black" label="Try again" @click="reloadApp"></q-btn>
                <q-btn class="full-width q-mb-sm" outline color="primary" label="Connect to a server" @click="switchToServer"></q-btn>
                <q-btn class="full-width" flat label="Choose again" @click="backToChooser"></q-btn>
            </q-card>
        </div>

        <q-layout v-else view="hHh lpR fFf" class="bg-background">
            <!-- Header -->
            <q-header class="bg-darker text-white app-header-wrap" height-hint="98">
                <div class="app-header">
                    <div class="header-brand row items-center">
                        <img src="./assets/icon.png" @click="home" class="logo" :class="{ spin: $1t.lock.value.locked }" />
                        <LogoText class='logo-text'></LogoText>
                    </div>

                    <div class="header-tabs">
                        <q-tabs class="app-tabs" style="padding-top: 8px">
                            <q-route-tab :disable="$1t.lock.value.locked" to="/" class="text-weight-bolder" aria-label="Home" @click="hideSide">
                                <q-icon name="mdi-home" size="sm"></q-icon>
                            </q-route-tab>
                            <q-route-tab :disable="$1t.lock.value.locked" to="/autotagger" class="text-weight-bolder" @click="hideSide" >Auto tag</q-route-tab >
                            <q-route-tab :disable="$1t.lock.value.locked" to="/audiofeatures" class="text-weight-bolder" @click="audioFeatures" >Audio features</q-route-tab >
                            <q-route-tab :disable="$1t.lock.value.locked" to="/quicktag" class="text-weight-bolder" @click="showSide" >Quick Tag</q-route-tab >
                            <q-route-tab :disable="$1t.lock.value.locked" to="/tageditor" class="text-weight-bolder" @click="hideSide" >Edit Tags</q-route-tab >
                            <q-route-tab :disable="$1t.lock.value.locked" to="/renamer" class="text-weight-bolder" @click="hideSide" >Auto Rename</q-route-tab>
                        </q-tabs>
                    </div>

                    <!-- Settings -->
                    <div class="header-actions row items-center">
                        <q-btn v-if="native" flat round dense icon="mdi-lan-connect" aria-label="Connection" @click="openServerDialog"></q-btn>
                        <q-btn flat round dense icon="mdi-cog" aria-label="Settings" @click="settings = true" ></q-btn>
                    </div>
                </div>
            </q-header>

            <!-- Help button -->
            <HelpButton v-if='$1t.info.value.ready'></HelpButton>

            <!-- Drawers -->
            <div v-if='$1t.info.value.ready'>
                <q-drawer :breakpoint="1000" v-model="left" side="left" :width="drawerSize" :behavior="drawerBehavior">
                    <div v-if="mobile" class="mobile-drawer-head row items-center justify-between q-px-md">
                        <span class="text-subtitle2 text-primary text-bold">Files</span>
                        <q-btn flat round icon="mdi-close" aria-label="Close" @click="left = false"></q-btn>
                    </div>
                    <QuickTagFileBrowser v-if='left'></QuickTagFileBrowser>
                </q-drawer>
                <q-drawer :breakpoint="1000" v-model="right" side="right" :width="drawerSize" :behavior="drawerBehavior">
                    <div v-if="mobile" class="mobile-drawer-head row items-center justify-between q-px-md">
                        <span class="text-subtitle2 text-primary text-bold">Custom tags</span>
                        <q-btn flat round icon="mdi-close" aria-label="Close" @click="right = false"></q-btn>
                    </div>
                    <QuickTagRight></QuickTagRight>
                </q-drawer>
            </div>

            <!-- Content -->
            <q-page-container class="content" ref="contentContainer">
                <router-view v-slot='{ Component }' v-if='$1t.info.value.ready'>
                    <transition name="fade">
                        <keep-alive :include='["AudioFeatures"]'>
                            <component :is='Component'></component>
                        </keep-alive>
                    </transition>
                </router-view>
                <!-- Loading -->
                <div v-if='!$1t.info.value.ready' class='row justify-center items-center' style='height: calc(100vh - 64px)'>
                    <q-circular-progress indeterminate color='primary' size='64px'></q-circular-progress>
                </div>
            </q-page-container>



            <!-- Footer -->
            <q-footer reveal class="bg-darker text-white app-footer" v-if="footer">
                
                <div v-if='isRoute("quicktag")'>
                    <QuickTagMoods v-if="$1t.quickTag.value.track"></QuickTagMoods>
                    <QuickTagGenreBar v-if="$1t.quickTag.value.track"></QuickTagGenreBar>
                </div>

                <PlayerBar v-if='($1t.settings.value.tagEditorPlayer && isRoute("tageditor")) || isRoute("quicktag")'></PlayerBar>
                
            </q-footer>
        </q-layout>

        <!-- Settings -->
        <Settings v-model="settings" @close="settingsClosed"></Settings>

        <!-- Min size dialog -->
        <q-dialog v-model="sizeDialog" persistent>
            <q-card>
                <q-card-section>
                    <div class="text-h6">Warning</div>
                </q-card-section>
                <q-card-section>
                    XTagger requires at least 1200x550 window size. Please
                    resize to continue.
                </q-card-section>
            </q-card>
        </q-dialog>

        <!-- Update dialog -->
        <q-dialog v-model="updateDialog">
            <q-card v-if="update">
                <q-card-section class="text-center">
                    <div class="text-h5">New update available!</div>
                </q-card-section>
                <q-card-section>
                    <div class="text-center">
                        <div class="text-h6 text-weight-bold">
                            {{ update.version }}
                        </div>
                        <br />
                        <div class="text-subtitle1" style="white-space: pre-line">{{ update.changelog }}</div>
                    </div>
                </q-card-section>
                <q-card-section class="justify-center row">
                    <q-btn color="primary" class="text-black" @click="$1t.url(update!.url)" > Download </q-btn>
                </q-card-section>
            </q-card>
        </q-dialog>

        <!-- Mobile connection dialog: standalone or server -->
        <q-dialog v-model="serverDialog">
            <q-card class="bg-dark q-pa-md" style="min-width: 320px; max-width: 92vw">
                <div class="text-h6 q-mb-sm">Connection</div>
                <div class="text-body2 q-mb-md">
                    Mode: <b>{{ mode === 'standalone' ? 'On this device' : 'Server' }}</b>
                </div>
                <template v-if="mode === 'standalone'">
                    <div class="text-body2 text-grey-5 q-mb-sm">
                        XTagger runs on this device. Music is tagged in this folder:
                        <code>{{ musicDir || '/' }}</code>
                    </div>
                    <div v-if="isAndroid && !storageGranted" class="q-mb-sm">
                        <div class="text-warning q-mb-xs">
                            XTagger needs file access to read and write music in your Music folder.
                        </div>
                        <q-btn color="primary" text-color="black" label="Allow file access" @click="requestStorage"></q-btn>
                    </div>
                    <div v-if="engineError" class="text-negative q-mb-sm">{{ engineError }}</div>
                    <div class="row justify-end q-mt-md q-gutter-sm">
                        <q-btn flat label="Close" v-close-popup></q-btn>
                        <q-btn outline color="primary" label="Use a server" @click="switchToServer"></q-btn>
                        <q-btn color="primary" text-color="black" label="Reload" @click="reloadApp"></q-btn>
                    </div>
                </template>
                <template v-else>
                    <q-input filled dense v-model="serverInput" label="Server address" placeholder="http://192.168.1.20:36913" @keyup.enter="saveServer" />
                    <div v-if="serverError" class="text-negative q-mt-sm">{{ serverError }}</div>
                    <div class="row justify-end q-mt-md q-gutter-sm">
                        <q-btn flat label="Cancel" v-close-popup></q-btn>
                        <q-btn outline color="primary" label="Use on this device" @click="switchToStandalone"></q-btn>
                        <q-btn color="primary" text-color="black" label="Save and reload" @click="saveServer"></q-btn>
                    </div>
                </template>
            </q-card>
        </q-dialog>

        <!-- Folder browser dialog -->
        <q-dialog v-model='$1t.folderBrowser.value.open'>
            <FolderBrowser v-if='$1t.folderBrowser.value.open' :base='$1t.folderBrowser.value.basePath'></FolderBrowser>
        </q-dialog>
    </div>
</template>

<script lang='ts' setup>
import axios from 'axios';
import { Capacitor } from '@capacitor/core';

import { compareVersions } from 'compare-versions';
import { useQuasar } from 'quasar';
import {computed, nextTick, onMounted, onUpdated, ref, watch} from "vue";
import { useRoute, useRouter } from "vue-router";
import { get1t } from "./scripts/onetagger.js";
import XTaggerEngine from "./scripts/engine.js";
import {
    isNative, getMode, setMode, clearMode,
    getServerUrl, setServerUrl, normalizeServerUrl,
    getLocalUrl, getMusicDir, getEngineError
} from "./scripts/utils.js";

import HelpButton from './components/HelpButton.vue';
import Settings from './components/Settings.vue';
import QuickTagRight from './components/QuickTagRight.vue';
import QuickTagGenreBar from './components/QuickTagGenreBar.vue';
import QuickTagMoods from './components/QuickTagMoods.vue';
import QuickTagFileBrowser from './components/QuickTagFileBrowser.vue';
import PlayerBar from './components/PlayerBar.vue';
import FolderBrowser from './components/FolderBrowser.vue';
import LogoText from './components/LogoText.vue';

const $1t = get1t();
const $q = useQuasar();
const router = useRouter();

const left = ref(false);
const right = ref(false);
const footer = ref(false);
const settings = ref(false);
const sizeDialog = ref(false);
const update = ref<undefined | { url: string, version: string, changelog: string }>(undefined);
const updateDialog = ref(false);

// Mobile: standalone (engine on this device) or server (XTagger on the network)
const native = isNative();
const isAndroid = native && Capacitor.getPlatform() === 'android';
const mode = ref(getMode());
const musicDir = ref(getMusicDir());
const engineError = ref(getEngineError());
const showChooser = ref(native && !mode.value);
const needsServer = ref(native && mode.value === 'server' && !getServerUrl());
const standaloneFailed = ref(native && mode.value === 'standalone' && !getLocalUrl());
const storageGranted = ref(!isAndroid);
const serverDialog = ref(false);
const serverInput = ref(getServerUrl());
const serverError = ref("");

// Phone and tablet layout (Quasar md breakpoint is 1024px)
const mobile = computed(() => $q.screen.lt.md);
const drawerBehavior = computed(() => (mobile.value ? 'mobile' : 'default'));
const drawerSize = computed(() => (mobile.value ? Math.min(Math.round($q.screen.width * 0.86), 380) : 200));

// Hide/Show footer and drawer
function hideSide() {
    left.value = false;
    right.value = false;
    footer.value = false;
};

function showSide() {
    // On phones the drawers are overlays: keep them closed until asked for
    if (mobile.value) {
        left.value = false;
        right.value = false;
    } else {
        left.value = true;
        right.value = true;
    }
    footer.value = true;
}

// QuickTag mobile toolbar opens one drawer at a time
function openMobileDrawer(side: string) {
    if (side === 'left') {
        right.value = false;
        left.value = true;
    } else {
        left.value = false;
        right.value = true;
    }
}

function closeMobileDrawers() {
    if (!mobile.value) return;
    left.value = false;
    right.value = false;
}

// Navigate to homepage
function home() {
    if (!$1t.lock.value.locked) {
        hideSide();
        router.push("/");
    }
};

/// Navigate to audio features
function audioFeatures() {
    if (!$1t.lock.value.locked) {
        hideSide();
        router.push("/audiofeatures");
    }
}

/// Check if is on route
function isRoute(route: string) {
    return router.currentRoute.value.path.includes(route);
}

/// Open the connection dialog (mobile)
function openServerDialog() {
    serverInput.value = getServerUrl();
    serverError.value = "";
    serverDialog.value = true;
}

/// Pick standalone mode: the engine runs on this device
function chooseStandalone() {
    setMode('standalone');
    // Android needs file access to tag music in shared folders
    if (isAndroid) {
        XTaggerEngine.requestStorage().catch(() => {});
    }
    window.location.reload();
}

/// Pick server mode: connect to XTagger on the network
function chooseServer() {
    setMode('server');
    window.location.reload();
}

/// Forget the picked mode and show the first-start choice again
function backToChooser() {
    clearMode();
    window.location.reload();
}

function reloadApp() {
    window.location.reload();
}

function switchToServer() {
    setMode('server');
    window.location.reload();
}

function switchToStandalone() {
    setMode('standalone');
    window.location.reload();
}

/// Read the Android file access state
async function refreshStorage() {
    if (!isAndroid) return;
    try {
        const res = await XTaggerEngine.storageStatus();
        storageGranted.value = !!res.granted;
    } catch (e) {}
}

/// Ask for file access (opens the Android system screen)
function requestStorage() {
    XTaggerEngine.requestStorage().catch(() => {});
    // The system screen opens over the app; check again when the user comes back
    setTimeout(refreshStorage, 500);
}

/// Save the server address and reload (mobile)
function saveServer() {
    const url = normalizeServerUrl(serverInput.value);
    if (!/^https?:\/\/[^\s/]+/i.test(url)) {
        serverError.value = "Enter an address like http://192.168.1.20:36913";
        return;
    }
    setServerUrl(url);
    window.location.reload();
}

/// Turn simple GitHub release Markdown into plain text
function formatReleaseNotes(body: string) {
    return body
        .replace(/\r\n/g, "\n")
        .replace(/^#{1,6}\s*/gm, "")
        .replace(/\*\*(.*?)\*\*/g, "$1")
        .replace(/^[-*]\s+/gm, "• ")
        .trim();
}

/// Check for updates
async function checkUpdates() {
    // Fetch latest release from the XTagger GitHub repository
    let data: { version: string, url: string, changelog: string } | null = null;
    try {
        let res = await axios.get("https://api.github.com/repos/shido275/xtagger/releases/latest", {
            headers: { Accept: "application/vnd.github+json" }
        });
        let release = res.data;
        if (!release || release.draft || release.prerelease || !release.tag_name) return;
        data = {
            version: String(release.tag_name).replace(/^v/, ""),
            url: release.html_url,
            changelog: formatReleaseNotes(release.body || "")
        };
    } catch (e) {
        return;
    }
    if (!data) return;
    // New version
    try {
        if (compareVersions(data.version, $1t.info.value.version) == 1) {
            update.value = data;
            $q.notify({
                message: `New update available (${data.version})!`,
                timeout: 10000,
                progress: true,
                actions: [
                    {
                        label: "Show",
                        handler: () => {
                            updateDialog.value = true;
                        },
                    },
                ],
                position: 'top-right'
            });
        }
    } catch (e) {
        // Ignore invalid version strings
    }
}

// When settings closed
function settingsClosed() {
    settings.value = false;
    $1t.quickTagUnfocus();
}

function setWaveformWidth() {
    // Narrow screens use a compact waveform, like the desktop layout at its minimum size
    const wave = window.innerWidth < 1024 ? 40 : Math.min(Math.round(20 + ((window.innerWidth - 1200) / 10)), 70);
    document.documentElement.style.setProperty('--waveform-wave', wave.toString());
}

// Setup
onMounted(() => {
    $q.dark.set(true);

    // QuickTag view buttons open and close the side drawers on mobile
    $1t.openMobileDrawer = openMobileDrawer;
    $1t.closeMobileDrawers = closeMobileDrawers;

    // Handle resize to apply min height/width
    setWaveformWidth();
    window.addEventListener("resize", () => {
        // Fix waveform
        setWaveformWidth();
        
        // Narrow screens use the mobile layout, so only warn on desktop-sized widths
        if (!native && window.innerWidth >= 1024 && (window.innerHeight < 550 || window.innerWidth < 1200)) {
            sizeDialog.value = true;
        } else {
            sizeDialog.value = false;
        }
    });

    // Show QT sidebar
    if (isRoute('quicktag')) {
        showSide();
    }
    // Player
    if (isRoute('tageditor')) {
        footer.value = true;
    }

    // Mobile: check file access and ask for it before the first standalone use
    if (isAndroid) {
        document.addEventListener('visibilitychange', () => {
            if (!document.hidden) refreshStorage();
        });
        refreshStorage().then(() => {
            if (mode.value === 'standalone' && !storageGranted.value) {
                serverDialog.value = true;
            }
        });
    }

    // Wait for app to load to check for updates
    setTimeout(() => checkUpdates(), 5000);
});

// Dont show scrollbar while transition (desktop only)
const contentContainer = ref(null);
watch(useRoute(), (r) => {
    if (mobile.value) {
        // Touch layout: open every page at the top
        nextTick(() => {
            // @ts-ignore
            if (contentContainer.value) contentContainer.value.$el.scrollTop = 0;
        });
    } else {
        // @ts-ignore
        contentContainer.value!.$el.style.overflowY = "hidden";
    }
    if (r.path == '/quicktag') showSide();
    if (r.path == '/tageditor') {
        hideSide();
        footer.value = true;
    }
});

// Show again scrollbar after transition (desktop only)
onUpdated(() => {
    if (mobile.value) return;
    setTimeout(() => {
        // @ts-ignore
        if (contentContainer.value) contentContainer.value!.$el.style.overflowY = "auto";
    }, 250);
});

</script>

<style lang='scss'>
.connect-screen {
    min-height: 100vh;
    padding: 16px;
    overflow-y: auto;
}

.connect-card {
    width: 100%;
    max-width: 440px;
}

.content {
    overflow-y: auto !important;
    height: calc(100vh);
    min-height: 100vh;
}

/* Header */
.app-header {
    display: flex;
    align-items: center;
    height: 58px;
    padding: 0 8px;
}

.header-brand {
    width: 16.5%;
    height: 58px;
    flex: 0 0 auto;
    min-width: 0;
}

.header-brand .logo {
    height: 42px;
    margin-top: 8px;
}

.header-brand .logo-text {
    margin-top: 8px;
    margin-left: 4px;
}

.header-tabs {
    flex: 1 1 auto;
    min-width: 0;
}

.header-actions {
    width: 16.5%;
    flex: 0 0 auto;
    justify-content: flex-end;
}

.header-actions .q-btn {
    margin: 0 2px;
}

.logo {
    cursor: pointer;
}

@media (max-width: 1023px) {
    /* The page container fills the visible screen, also while browser bars move */
    .content {
        height: 100vh;
        height: 100dvh;
        min-height: 0;
        overscroll-behavior: none;
    }

    .app-header-wrap {
        padding-top: var(--safe-area-inset-top, env(safe-area-inset-top, 0px));
    }

    .app-header {
        height: auto;
        flex-wrap: wrap;
        padding: 0 4px;
    }

    .header-brand {
        order: 1;
        flex: 1 1 auto;
        height: 48px;
        width: auto;
    }

    .header-brand .logo {
        height: 34px;
        margin-top: 0;
    }

    .header-brand .logo-text {
        height: 28px;
        margin-top: 0;
    }

    .header-actions {
        order: 2;
        width: auto;
    }

    .header-actions .q-btn {
        min-width: 44px;
        min-height: 44px;
        font-size: 22px;
    }

    .header-tabs {
        order: 3;
        flex: 0 0 100%;
        width: 100%;
    }

    .app-tabs {
        padding-top: 0 !important;
    }

    .app-tabs .q-tab {
        min-height: 44px;
        padding: 0 12px;
        font-size: 13px;
        flex: 0 0 auto;
    }

    .app-tabs .q-tab .q-icon {
        font-size: 22px;
    }

    /* Swipe the tab strip sideways on small screens */
    .app-tabs .q-tabs__content {
        overflow-x: auto !important;
        overflow-y: hidden !important;
        -webkit-overflow-scrolling: touch;
        scrollbar-width: none;
    }

    .app-tabs .q-tabs__content::-webkit-scrollbar {
        display: none;
    }

    .app-tabs .q-tabs__arrows {
        display: none !important;
    }

    .app-footer {
        padding-bottom: var(--safe-area-inset-bottom, env(safe-area-inset-bottom, 0px));
    }

    .mobile-drawer-head {
        height: calc(48px + var(--safe-area-inset-top, env(safe-area-inset-top, 0px)));
        padding-top: var(--safe-area-inset-top, env(safe-area-inset-top, 0px));
        border-bottom: 1px solid #2c2c2c;
    }

    .mobile-drawer-head .q-btn {
        min-width: 44px;
        min-height: 44px;
    }
}

.fade-enter-active,
.fade-leave-active {
    transition-property: opacity;
    transition-duration: 0.25s;
}
.fade-enter-active {
    transition-delay: 0.25s;
}
.fade-enter,
.fade-leave-active {
    opacity: 0;
}

@keyframes rotation {
    from {
        transform: rotate(0deg);
    }
    to {
        transform: rotate(360deg);
    }
}

.spin {
    animation: rotation 2s infinite linear;
}

/* Hide tabs arrow */
.q-tabs__arrow { 
    opacity: 0 !important;
}
.q-tab__indicator {
    background-color: var(--q-primary) !important;
    color: var(--q-primary) !important;
}
</style>