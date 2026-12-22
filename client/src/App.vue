<template>
    <div>
        <!-- Mobile: pick the XTagger server on first start -->
        <div v-if="needsServer" class="connect-screen row justify-center items-center">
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
            </q-card>
        </div>

        <q-layout v-if="!needsServer" view="hHh lpR fFf" class="bg-background">
            <!-- Header -->
            <q-header class="bg-darker text-white" height-hint="98">
                <q-toolbar class="row justify-between">
                    <div class="col-2 row" style="height: 58px">
                        <img src="./assets/icon.png" height="42" @click="home" class="logo q-mt-sm" :class="{ spin: $1t.lock.value.locked }" />
                        <LogoText class='q-mt-sm q-ml-xs'></LogoText>
                    </div>
                    
                    <div class="col-8">
                        <q-tabs style="padding-top: 8px">
                            <q-route-tab :disable="$1t.lock.value.locked" to="/" class="text-weight-bolder" @click="hideSide">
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
                    <div class="col-2 row justify-end items-center">
                        <q-btn v-if="native" flat round dense icon="mdi-lan-connect" @click="openServerDialog"></q-btn>
                        <q-btn flat round dense icon="mdi-cog" @click="settings = true" ></q-btn>
                    </div>
                </q-toolbar>
            </q-header>

            <!-- Help button -->
            <HelpButton v-if='$1t.info.value.ready'></HelpButton>

            <!-- Drawers -->
            <div v-if='$1t.info.value.ready'>
                <q-drawer :breakpoint="1000" v-model="left" side="left" :width="200" >
                    <QuickTagFileBrowser v-if='left'></QuickTagFileBrowser>
                </q-drawer>
                <q-drawer :breakpoint="1000" v-model="right" side="right" :width="200" >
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
            <q-footer reveal class="bg-darker text-white" v-if="footer">
                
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

        <!-- Mobile server dialog -->
        <q-dialog v-model="serverDialog">
            <q-card class="bg-dark q-pa-md" style="min-width: 320px; max-width: 92vw">
                <div class="text-h6 q-mb-sm">Server</div>
                <q-input filled dense v-model="serverInput" label="Server address" placeholder="http://192.168.1.20:36913" @keyup.enter="saveServer" />
                <div v-if="serverError" class="text-negative q-mt-sm">{{ serverError }}</div>
                <div class="row justify-end q-mt-md q-gutter-sm">
                    <q-btn flat label="Cancel" v-close-popup></q-btn>
                    <q-btn color="primary" text-color="black" label="Save and reload" @click="saveServer"></q-btn>
                </div>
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

import { compareVersions } from 'compare-versions';
import { useQuasar } from 'quasar';
import {computed, onMounted, onUpdated, ref, watch} from "vue";
import { useRoute, useRouter } from "vue-router";
import { get1t } from "./scripts/onetagger.js";
import { getServerUrl, isNative, normalizeServerUrl, setServerUrl } from "./scripts/utils.js";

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

// Mobile: the app needs an XTagger server on the local network
const native = isNative();
const needsServer = ref(native && !getServerUrl());
const serverDialog = ref(false);
const serverInput = ref(getServerUrl());
const serverError = ref("");

// Hide/Show footer and drawer
function hideSide() {
    left.value = false;
    right.value = false;
    footer.value = false;
};

function showSide() {
    left.value = true;
    right.value = true;
    footer.value = true;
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

/// Open the server dialog (mobile)
function openServerDialog() {
    serverInput.value = getServerUrl();
    serverError.value = "";
    serverDialog.value = true;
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
    document.documentElement.style.setProperty('--waveform-wave', Math.min(Math.round(20 + ((window.innerWidth - 1200) / 10)), 70).toString());
}

// Setup
onMounted(() => {
    $q.dark.set(true);

    // Handle resize to apply min height/width
    setWaveformWidth();
    window.addEventListener("resize", () => {
        // Fix waveform
        setWaveformWidth();
        
        if (!native && (window.innerHeight < 550 || window.innerWidth < 1200)) {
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

    // Wait for app to load to check for updates
    setTimeout(() => checkUpdates(), 5000);
});

// Dont show scrollbar while transition
const contentContainer = ref(null);
watch(useRoute(), (r) => {
    // @ts-ignore
    contentContainer.value!.$el.style.overflowY = "hidden";
    if (r.path == '/quicktag') showSide();
    if (r.path == '/tageditor') {
        hideSide();
        footer.value = true;
    }
});

// Show again scrollbar after transition
onUpdated(() => {
    setTimeout(() => {
        // @ts-ignore
        contentContainer.value!.$el.style.overflowY = "auto";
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

.logo {
    cursor: pointer;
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