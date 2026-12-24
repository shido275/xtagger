<template>
<div class='player-bar'>

    <div class="row q-mx-md player-bar-grid">
        <!-- Meta -->
        <div class="row col-2 player-meta">

            <!-- Album art -->
            <div class='q-mt-sm player-art'>
                <q-img 
                    :src='art' 
                    width='46px' 
                    height='46px' 
                    class='rounded-borders' 
                    :placeholder-src='PLACEHOLDER_IMG'
                >
                    <template v-slot:error>
                        <q-img :src='PLACEHOLDER_IMG' width='46px' height='46px' class='rounded-borders'></q-img>
                    </template>
                </q-img>
            </div>

            <div class="column q-mt-sm q-pt-xs q-pl-sm player-meta-text" style="width: calc(100% - 50px);">
                <div class="text-caption text-weight-bold full-width">
                    <div v-if="$1t.player.value.title" class="text-no-wrap overflow-hidden" style="text-overflow: ellipsis">
                        {{ $1t.player.value.title }}
                    </div>
                </div>

                <div class="text-caption full-width text-grey-5">
                    <div v-if="$1t.player.value.artists" class="text-no-wrap overflow-hidden" style="text-overflow: ellipsis">
                        {{ $1t.player.value.artists.join(', ') }}
                    </div>
                </div>
            </div>

        </div>

        <div class="col-8 player-center">
            <div class='row justify-center player-controls'>
                <div class='q-mt-sm player-play'>
                    <!-- Play button -->
                    <q-btn
                        round
                        flat
                        icon="mdi-play"
                        class="q-mr-sm"
                        :ripple="false"
                        v-if="!$1t.player.value.playing"
                        @click="$1t.player.value.play()"
                        ref='playButton'
                    ></q-btn>
                    <!-- Pause -->
                    <q-btn
                        round
                        flat
                        icon="mdi-pause"
                        class="q-mr-sm"
                        :ripple="false"
                        v-else
                        @click="$1t.player.value.pause()"
                        ref='playButton'
                    ></q-btn>
                </div>
    
                <div class='player-wave'><Waveform></Waveform></div>
            </div>
        </div>

        <div class='row col-2 justify-end player-actions'>
            <!-- Playlist -->
            <div v-if='enablePlaylist'>
                <PlaylistDropZone
                    tiny
                    v-model="qtPlaylist"
                    @update:model-value="loadQTPlaylist(); $1t.quickTagUnfocus()"
                    @click.native='$1t.onQuickTagEvent("generatePlaylist"); $1t.quickTagUnfocus()'                    
                    class="q-mt-sm q-mr-sm"
                ></PlaylistDropZone>
            </div>
    
            <!-- Volume -->
            <div class="q-pt-sm" style="width: 88px">
                <q-slider
                    v-model="$1t.player.value.volume"
                    :min="0.0"
                    :max="1.0"
                    :step="0.01"
                    @update:model-value="(v: any) => $1t.player.value.setVolume(v)"
                    @change="$1t.saveSettings(false)"
                    style="margin-top: 6px"
                ></q-slider>
            </div>
    
        </div>
    </div>

</div>
</template>

<script lang='ts' setup>
import Waveform from './Waveform.vue';
import PlaylistDropZone from "./PlaylistDropZone.vue";
import { Playlist, httpUrl } from '../scripts/utils';
import { computed, onDeactivated, onMounted, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useRoute, useRouter } from 'vue-router';
import { PLACEHOLDER_IMG } from '../scripts/quicktag';

const $1t = get1t();
const qtPlaylist = ref<Playlist>({});
const enablePlaylist = ref(true);
const playButton = ref<any>();

function browseQuickTag() {
    $1t.browse('qt', $1t.settings.value.path);
    $1t.quickTagUnfocus();
}

// Load quicktag playlist
function loadQTPlaylist() {
    if (!qtPlaylist.value || !qtPlaylist.value.data) {
        $1t.loadQuickTag();
        return;
    }
    $1t.loadQuickTag(qtPlaylist.value);
}

onMounted(() => {
    // Unfocus callback
    $1t.quickTagUnfocus = () => {
        playButton.value!.$el.focus();
        playButton.value!.$el.blur();
    }
    // Enable playlist dropzone
    enablePlaylist.value = useRouter().currentRoute.value.path.includes('quicktag');
});

onDeactivated(() => $1t.quickTagUnfocus = () => {});

watch(useRoute(), (r) => {
    if (r.path == '/quicktag') enablePlaylist.value = true;
    else enablePlaylist.value = false;
});

const art = computed(() => `${httpUrl()}/thumb?path=${encodeURIComponent($1t.player.value.path??'')}`);

</script>

<style>
@media (max-width: 1023px) {
    /* On phones the player is: play button + title, waveform below */
    .player-bar-grid {
        display: grid;
        grid-template-columns: auto minmax(0, 1fr);
        grid-template-areas: "play meta" "wave wave";
        align-items: center;
        margin: 0 6px !important;
    }

    .player-bar-grid .player-center,
    .player-bar-grid .player-controls {
        display: contents;
    }

    .player-play {
        grid-area: play;
        margin: 0 4px 0 0 !important;
    }

    .player-play .q-btn {
        min-width: 44px;
        min-height: 44px;
        font-size: 26px;
    }

    .player-meta {
        grid-area: meta;
        flex-wrap: nowrap !important;
        width: 100% !important;
        max-width: none !important;
        min-width: 0;
        height: 46px;
        align-items: center;
    }

    .player-art {
        display: none;
    }

    .player-meta-text {
        flex: 1 1 auto;
        min-width: 0;
        width: 100% !important;
        max-width: none !important;
        margin-top: 0 !important;
        padding: 0 4px !important;
    }

    .player-meta-text > .full-width {
        width: 100% !important;
    }

    .player-meta-text .text-caption {
        font-size: 13px;
    }

    .player-wave {
        grid-area: wave;
        width: 100%;
        overflow: hidden;
        margin-top: -2px;
    }

    .player-wave .row {
        padding-right: 0 !important;
        margin-left: 4px;
        margin-right: 4px;
    }

    .player-actions {
        display: none;
    }
}
</style>