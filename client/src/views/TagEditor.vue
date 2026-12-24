<template>
<div class='full-height'>

    <div class='row full-height'>
        <!-- File browser -->
        <div 
            @contextmenu.prevent="" 
            v-if='!mobile || !file'
            class='q-px-md q-pt-md bg-darker te-browser' 
            :class='{"col-4": !$1t.settings.value.tagEditorDouble, "col-3": $1t.settings.value.tagEditorDouble}'
            style='max-height: 100%; overflow-y: scroll;'
        >
            <div class='text-weight-bold text-subtitle2 clickable path-display' @click='browse'>
                <div class='row inline'>
                    <span style="direction:ltr;" class='text-primary monospace'>{{path}}</span>
                </div>
            </div>
            <div class='q-mt-sm'>

                <!-- Filter -->
                <q-input dense filled label='Filter' class='q-mb-sm' @update:model-value='(v: any) => applyFilter(v as string)' v-model='filter'></q-input>

                <!-- Parent -->
                <div class='q-mb-sm clickable te-file' @click='loadFiles("..")'>
                    <q-icon size='xs' class='q-mb-xs text-grey-4' name='mdi-folder-upload'></q-icon>
                    <span class='q-ml-sm text-caption text-grey-4'>Parent folder</span>
                </div>

                <draggable 
                    id='fileList' 
                    :move='onFileMove' 
                    group='files' 
                    :list='files' 
                    item-key='filename'
                    @change='onFileDrag'>
                    <template #item='{ element: file }'>
                        <div 
                            class='clickable te-file' 
                            @click='(file.dir || file.playlist) ? loadFiles(file.filename) : loadFile(file.path)'
                            :class='{"text-primary": isSelected(file.path), "text-grey-4": !isSelected(file.path)}'
                        >
                            <q-icon size='xs' class='q-mb-xs text-grey-4' v-if='!file.dir && !file.playlist' name='mdi-music'></q-icon>
                            <q-icon size='xs' class='q-mb-xs text-grey-4' v-if='file.dir' name='mdi-folder'></q-icon>
                            <q-icon size='xs' class='q-mb-xs text-grey-4' v-if='file.playlist' name='mdi-playlist-music'></q-icon>
                            <span class='q-ml-sm text-caption'>{{file.filename}}</span>
                        </div>
                    </template>

                    
                </draggable>
            </div>
        </div>

        <!-- Custom list -->
        <div 
            @contextmenu.prevent="" 
            class='col-3 bg-darker q-px-md q-pt-sm' 
            v-if='!mobile && $1t.settings.value.tagEditorDouble'
            style='max-height: 100%; overflow-y: scroll;'
        >
            <div class='bg-darker separator'></div>
            <div class='row justify-between'>
                <div class='text-weight-bold text-subtitle2 text-primary q-pb-sm'>Your list</div>
                <div>
                    <q-btn round dense size='xs' flat style='margin-right: 2px;' @click='clearCustom'>
                        <q-icon name='mdi-close' color='red'></q-icon>
                    </q-btn>
                </div>
            </div>
            
            <draggable 
                group='files' 
                :move='onFileMove' 
                :list='customList' 
                @change='onFileDrag' 
                style='height: calc(100% - 32px)'
                :item-key="(e: any) => `//CUSTOM${e}`"
            >
                <template #item='{ element: f }'>
                    <div class='row'>
                        <div 
                            @click='loadFile(f)' 
                            class='te-file clickable q-my-xs q-mr-sm' 
                            style='width: calc(100% - 32px)' 
                            :class='{"text-primary": isSelected(f), "text-grey-4": !isSelected(f)}'
                        >
                            <span>{{filename(f)}}</span>
                        </div>
                        <div>
                            <q-btn size='xs' class='q-mt-xs' flat round style='float: right;' @click='removeCustom(f)'>
                                <q-icon name='mdi-close' color='red'></q-icon>
                            </q-btn>
                        </div>
                    </div>
                </template>
            </draggable>
        </div>

        <!-- Tags -->
        <div 
            v-if='!mobile || file'
            class='te-tags'
            :class='{"col-8": !$1t.settings.value.tagEditorDouble, "col-6": $1t.settings.value.tagEditorDouble}'
            style='max-height: 100%; overflow-y: scroll;'>
            <!-- Mobile: back to the file list -->
            <div v-if='mobile' class='te-mobile-bar row items-center'>
                <q-btn flat dense icon='mdi-arrow-left' label='Files' no-caps color='primary' @click='backToFiles'></q-btn>
                <div class='col text-right text-grey-5 text-caption monospace ellipsis'>{{ file.filename }}</div>
            </div>
            <div v-if='!file' class='justify-center items-center content-center row full-height'>
                
                <div class='col-12 text-subtitle2 text-bold text-primary text-center q-my-sm'>NO FILE SELECTED</div><br>
                <span class='text-center text-subtitle2 text-grey-6'>Tip: <span class='keybind-icon q-px-sm text-caption text-bold'>CLICK</span> the path to open a folder and select an audio file</span>
            </div>

            <div v-if='file' class='q-px-md te-tags-content'>
                <div class='text-center q-py-md text-subtitle2 text-grey-5 monospace te-filename'>{{file.filename}}</div>

                <!-- Picard metadata -->
                <div class='q-mt-md'>
                    <div class='row items-center justify-between q-col-gutter-xs'>
                        <div class='text-uppercase text-primary text-weight-medium'>
                            Metadata <span class="text-grey-4 monospace text-caption q-pl-xs">Picard</span>
                        </div>
                        <div class='row q-gutter-xs'>
                            <q-btn dense push color='primary' class='rounded-borders q-px-sm q-py-xs text-black text-weight-medium text-caption' label='MusicBrainz Lookup' @click='openPicardLookup'></q-btn>
                            <q-btn dense push color='primary' class='rounded-borders q-px-sm q-py-xs text-black text-weight-medium text-caption' label='Submit to MusicBrainz' @click='openMusicBrainzSubmit'></q-btn>
                        </div>
                    </div>
                    <div class='q-mt-sm'>
                        <template v-for='field in file.picard' :key='"picard-"+field.id'>
                            <div v-if='field.id == "musicbrainz_recordingid"' class='text-uppercase text-primary text-weight-medium q-mt-md q-mb-xs'>
                                MusicBrainz IDs
                            </div>
                            <div v-if='field.id == "lyrics"' class='q-my-sm'>
                                <div class='text-body2 text-primary text-weight-medium q-mb-xs'>
                                    {{field.name}} <span class='text-grey-5 monospace text-caption q-pl-xs'>{{field.id}}</span>
                                </div>
                                <q-input v-model='field.value' filled dense type='textarea' class='full-width' @change='onPicardChange(field.id)'></q-input>
                            </div>
                            <div v-else class='row q-my-xs items-center te-row te-row-stack'>
                                <div class='col-4 text-body2 text-primary text-weight-medium q-pr-xs te-row-label' style='overflow: hidden; text-overflow: ellipsis;'>
                                    {{field.name}}
                                    <span class='text-grey-5 monospace text-caption q-pl-xs'>{{field.id}}</span>
                                </div>
                                <q-input v-model='field.value' filled dense class='col-8 te-row-input' @change='onPicardChange(field.id)'></q-input>
                            </div>
                        </template>
                    </div>
                    <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 24px; margin-bottom: 20px;"' inset color="dark"/>
                    <div class='text-uppercase text-primary text-weight-medium q-mb-sm'>
                        All tags
                    </div>
                </div>
                <div class='q-mt-md'>
                    <div v-for='(tag, i) in Object.keys(file.tags)' :key='i' class='row q-my-sm te-row te-row-stack'>
                        <div class='col-3 text-body2 text-uppercase text-primary text-weight-medium q-mt-sm q-pr-xs te-row-label' style='text-overflow: ellipsis; overflow: hidden;'>
                            
                            <span v-if='ABSTRACTIONS[tag]'><span class='text-uppercase text-primary text-weight-medium'>{{ABSTRACTIONS[tag]}} </span><span class="text-grey-4 monospace text-caption"> {{tag}}</span></span>
                            <span v-if='!ABSTRACTIONS[tag]'>{{tag}}</span>
                        </div>
                        
                        
                        <q-input
                            v-model='file.tags[tag]'
                            filled
                            dense
                            class='col-8 te-row-input'
                            @change='onChange(tag)'
                        ></q-input>

                        <div class='col-1 q-pl-md q-pt-xs te-row-delete'>
                            <q-btn round dense flat @click='removeTag(tag)'>
                                <q-icon name='mdi-delete' class='text-red'></q-icon>
                            </q-btn>
                        </div>
                    </div>
                </div>
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 40px;"' inset color="dark"/>
                
                <!-- Add new tag -->
                <div class='row q-mt-lg te-row te-row-stack' style='margin-top: 40px;'>
                    <div class='col-3 q-pt-sm text-weight-medium text-grey-4 text-body2 te-row-label'>Add new text tag</div>
                    <TagField tageditor class='col-8 te-row-input' dense :format='tagFormat!' @update:model-value='newTag = $event'></TagField>
                    <div class='col-1 q-pl-md q-pt-xs te-row-delete'>
                        <q-btn round dense flat @click='addNewTag'>
                            <q-icon name='mdi-plus' class='text-primary'></q-icon>
                        </q-btn>
                    </div>
                </div>
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 20px; margin-bottom: 25px;"' inset color="dark"/>
                
                <!-- Album art -->
                <div class='text-uppercase text-primary text-weight-medium'>
                    Album art
                    <q-btn round flat class='q-mb-xs q-ml-sm' @click='addAlbumArtDialog = true'>
                        <q-icon name='mdi-plus' color='primary'></q-icon>
                    </q-btn>
                </div>
                <div class='text-grey-4 albumart-container text-center'>
                    <div v-for='(image, i) in file.images' :key='"art"+i' class='q-mr-md'>
                        <!-- <q-img :src='image.data' class='albumart clickable' @click='albumArt = image.data; showAlbumArt = true'></q-img>
                        <div class='q-pt-sm q-mb-md'>
                            <div v-if='file.format != "mp4"' class='text-caption'>{{image.kind}}</div>
                            <div v-if='file.format != "mp4"' class='text-caption'>{{image.description}}</div>
                            <div class='text-subtitle3 text-grey-6 monospace'>{{image.mime}} {{image.width}}x{{image.height}}</div>
                            <q-btn dense push color='red' class='rounded-borders q-px-md q-mt-sm text-weight-medium' @click='removeArt(i)'>Remove</q-btn>
                        </div> -->
                        <TagEditorAlbumArt 
                            :image='image' 
                            @click='albumArt = image.data; showAlbumArt = true' 
                            @remove='removeArt(i)'
                            @replace='addAlbumArt'
                        ></TagEditorAlbumArt>
                    </div>
                </div>

                <!-- ID3 specific tags -->
                <div v-if='file.id3'>
                    <!-- Comments -->
                    <div class='text-uppercase text-primary text-weight-medium'>
                        Comments <span class="text-grey-4 monospace text-caption q-pl-xs">COMM</span>
                        <q-btn round flat class='q-mb-xs q-ml-sm' @click='addID3Comment'>
                            <q-icon name='mdi-plus' color='primary'></q-icon>
                        </q-btn>
                    </div>
                    <div>
                        <div v-for='(comment, i) in file.id3.comments' :key='"comm"+i' class='row q-py-sm te-row-comment'>
                            <q-input
                                filled
                                dense
                                label='Language'
                                class='col-2 te-comment-lang'
                                v-model='file.id3.comments[i].lang'
                                maxlength='3'
                                @change='id3CommentsChange'
                            ></q-input>
                            <q-input
                                filled
                                dense
                                label='Description'
                                class='col-4 q-pl-sm te-comment-desc'
                                v-model='file.id3.comments[i].description'
                                @change='id3CommentsChange'
                            ></q-input>
                            <q-input
                                filled
                                dense
                                label='Text'
                                class='col-5 q-pl-sm te-comment-text'
                                v-model='file.id3.comments[i].text'
                                @change='id3CommentsChange'
                            ></q-input>
                            <div class='col-1 q-pl-md q-pt-xs te-row-delete'>
                                <q-btn round dense flat @click='removeID3Comment(i)'>
                                    <q-icon name='mdi-delete' class='text-red'></q-icon>
                                </q-btn>
                            </div>
                        </div>
                    </div>

                    <!-- Unsynchronized lyrics -->
                    <div class='text-uppercase text-primary text-weight-medium'>
                        Unsynchronized lyrics <span class="text-grey-4 monospace text-caption q-pl-xs">USLT</span>
                        <q-btn round flat class='q-mb-xs q-ml-sm' @click='addID3USLT'>
                            <q-icon name='mdi-plus' color='primary'></q-icon>
                        </q-btn>
                    </div>
                    <div>
                        <div v-for='(lyric, i) in file.id3.unsync_lyrics' :key='"uslt"+i' class='q-py-sm'>
                            <div class='row te-row-uslt'>
                                <q-input
                                    filled
                                    dense
                                    label='Language'
                                    class='col-3 te-uslt-lang'
                                    v-model='file.id3.unsync_lyrics[i].lang'
                                    maxlength='3'
                                    @change='id3USLTChange'
                                ></q-input>
                                <q-input
                                    filled
                                    dense
                                    label='Description'
                                    class='col-8 q-pl-md te-uslt-desc'
                                    v-model='file.id3.unsync_lyrics[i].description'
                                    @change='id3USLTChange'
                                ></q-input>
                                <div class='col-1 q-pl-md q-pt-xs te-row-delete'>
                                    <q-btn round dense flat @click='removeID3USLT(i)'>
                                        <q-icon name='mdi-delete' class='text-red'></q-icon>
                                    </q-btn>
                                </div>
                            </div>
                            <q-input
                                filled
                                dense
                                label='Text'
                                v-model='file.id3.unsync_lyrics[i].text'
                                type='textarea'
                                class='q-pt-sm q-pb-sm'
                                @change='id3USLTChange'
                            ></q-input>
                        </div>
                    </div>

                    <!-- Popularimeter -->
                    <div>
                        <div class='text-uppercase text-primary text-weight-medium'>
                            Popularimeter <span class="text-grey-4 monospace text-caption q-pl-xs">POPM</span>
                            <q-btn v-if='!file.id3.popularimeter' round flat class='q-mb-xs q-ml-sm' @click='addPOPM'>
                                <q-icon name='mdi-plus' color='primary'></q-icon>
                            </q-btn>
                        </div>
                        <div v-if='file.id3.popularimeter' class='row q-py-sm te-row-popm'>
                            <q-input
                                filled
                                dense
                                label='Email'
                                class='col-4 te-popm-email'
                                v-model='file.id3.popularimeter.email'
                                @change='id3POPMChange'
                            ></q-input>
                            <q-input
                                filled
                                dense
                                type='number'
                                label='Play count'
                                class='col-3 q-pl-sm te-popm-count'
                                v-model='file.id3.popularimeter.counter'
                                maxlength='9'
                                @change='id3POPMChange'
                            ></q-input>
                            <div class='col-4 q-pl-md te-popm-slider'>
                                <q-slider
                                    :min='0'
                                    :max='255'
                                    label
                                    label-text-color='black'
                                    :label-value='POPMLabel'
                                    v-model='file.id3.popularimeter.rating'
                                    @change='id3POPMChange'
                                ></q-slider>
                            </div>
                            <div class='col-1 q-pl-md q-pt-xs te-row-delete'>
                                <q-btn round dense flat @click='removePOPM'>
                                    <q-icon name='mdi-delete' class='text-red'></q-icon>
                                </q-btn>
                            </div>
                        </div>
                    </div>
                    <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 32px; margin-bottom: 25px;"' inset color="dark"/>
                    
                    <!-- ID3v2.4 -->
                    <div class='q-mt-lg text-center'>
                        <div class='text-subtitle2 text-bold text-primary custom-margin'>
                            OPTIONS
                        </div>
                    </div>
                    <div class='column flex-center'>
                        <q-toggle label='Use ID3v2.4' left-label style='width: 160px;' class='justify-between' v-model='id3v24'></q-toggle>
                    </div>
            </div>

            <!-- Save, Manual tag -->
            <q-page-sticky position='bottom-right' :offset='mobile ? [10, 10] : [36, 18]'>
                <div class='row te-save-btns'>
                    <q-btn dense
                        push
                        @click='manualTagPath = file.path'
                        color="primary"
                        class='rounded-borders q-px-md q-mt-xs text-black text-weight-medium q-mr-md'
                        label="Manual Tag"
                    ></q-btn>

                    <q-btn dense
                        push
                        @click='save'
                        color="primary"
                        class='rounded-borders q-px-md q-mt-xs text-black text-weight-medium'
                        label="Save"
                    ></q-btn>
                </div>
            </q-page-sticky>

            </div>
        </div>
    </div>

    <!-- Album art dialog -->
    <q-dialog v-model='showAlbumArt' @hide='albumArt = null'>
        <q-img class='te-art-preview' :src='albumArt' style='max-width: 50%;'></q-img>
    </q-dialog>

    <!-- Add album art dialog -->
    <q-dialog v-model='addAlbumArtDialog'>
        <AddAlbumArt :types='albumArtTypes' @close='addAlbumArtDialog = false' @save='addAlbumArt'></AddAlbumArt>
    </q-dialog>

    <!-- Manual Tag -->
    <ManualTag :path='manualTagPath' @exit='loadFile(manualTagPath!); manualTagPath = undefined;'></ManualTag>

    <!-- MusicBrainz lookup (Picard) -->
    <q-dialog v-model='picardLookupOpen'>
        <q-card class='te-picard-card' style='min-width: 720px; max-width: 820px;'>
            <q-card-section>
                <div class='text-subtitle2 q-mb-xs text-bold text-center text-primary'>MUSICBRAINZ LOOKUP</div>
                <div class='text-caption text-grey-6 text-center q-mb-md'>Search MusicBrainz and load release metadata, Picard style</div>
                <div class='row q-col-gutter-sm te-picard-search'>
                    <q-input class='col-9 te-picard-input' dense filled v-model='picardQuery' label='Search MusicBrainz' @keyup.enter='picardSearch'></q-input>
                    <div class='col-3 te-picard-btn'>
                        <q-btn class='full-width' dense push color='primary' :loading='picardSearchBusy' :disable='picardSearchBusy || picardLoadBusy' @click='picardSearch' label='Search'></q-btn>
                    </div>
                </div>
            </q-card-section>
            <q-card-section style='max-height: 50vh; overflow-y: scroll;' class='q-pt-none'>
                <q-linear-progress v-if='picardSearchBusy || picardLoadBusy' indeterminate color='primary' class='q-mb-sm'></q-linear-progress>
                <div v-if='!picardSearchBusy && picardResults.length == 0' class='text-center text-grey-6 q-py-md'>
                    No results. Change the search text and try again.
                </div>
                <q-list v-if='picardResults.length > 0' dense separator>
                    <q-item v-for='(r, i) in picardResults' :key='i' clickable v-ripple @click='loadPicardResult(r)'>
                        <q-item-section>
                            <q-item-label class='text-grey-3 text-weight-medium'>
                                {{r.title}} <span class='text-grey-5'>— {{r.artist}}</span>
                            </q-item-label>
                            <q-item-label caption class='text-grey-5'>
                                {{r.album}}<span v-if='r.albumArtist'> · {{r.albumArtist}}</span><span v-if='r.releaseType'> · {{r.releaseType}}</span><span v-if='r.trackNumber'> · Track {{r.trackNumber}}<span v-if='r.trackTotal'>/{{r.trackTotal}}</span></span><span v-if='r.discNumber && r.discNumber > 1'> · Disc {{r.discNumber}}</span><span v-if='r.releaseStatus'> · {{r.releaseStatus}}</span>
                            </q-item-label>
                        </q-item-section>
                        <q-item-section side>
                            <q-icon name='mdi-download' color='primary'></q-icon>
                        </q-item-section>
                    </q-item>
                </q-list>
            </q-card-section>
            <q-card-section class='row justify-end'>
                <q-btn flat color='red' @click='picardLookupOpen = false' label='Close' :disable='picardLoadBusy'></q-btn>
            </q-card-section>
        </q-card>
    </q-dialog>

    <!-- Submit to MusicBrainz -->
    <q-dialog v-model='mbSubmitOpen'>
        <q-card style='width: 560px; max-width: 95vw;'>
            <q-card-section>
                <div class='text-subtitle2 q-mb-xs text-bold text-center text-primary'>SUBMIT TO MUSICBRAINZ</div>
                <div class='text-caption text-grey-6 text-center q-mb-md'>Send ISRCs, genre tags and the release barcode to MusicBrainz</div>

                <div class='text-uppercase text-primary text-weight-medium q-mb-xs'>MusicBrainz account</div>
                <div class='row q-col-gutter-sm'>
                    <q-input class='col-12 col-sm-6' dense filled v-model='mbUsername' label='Username'></q-input>
                    <q-input class='col-12 col-sm-6' dense filled v-model='mbToken' label='Token' type='password' autocomplete='off'></q-input>
                </div>
                <div class='text-caption text-grey-6 q-mt-xs'>
                    Create an application token on the
                    <span class='clickable text-primary' @click='$1t.url("https://musicbrainz.org/account/applications")'>MusicBrainz applications page</span>.
                </div>

                <div class='text-uppercase text-primary text-weight-medium q-mt-md q-mb-xs'>Recording</div>
                <div v-if='mbRecordingId' class='text-body2 text-grey-4 q-mb-sm'>
                    {{picardValue('artist')}}<span v-if='picardValue("artist") && picardValue("title")'> — </span>{{picardValue('title')}}
                    <div class='text-grey-6 monospace text-caption'>{{mbRecordingId}}</div>
                </div>
                <div v-else class='text-body2 text-grey-6 q-mb-sm'>
                    No MusicBrainz recording ID in this file. Use MusicBrainz Lookup first. ISRCs and tags need it.
                </div>
                <div class='row q-col-gutter-sm'>
                    <q-input class='col-12 col-sm-6' dense filled v-model='mbIsrc' label='ISRC' :disable='!mbRecordingId'></q-input>
                    <q-input class='col-12 col-sm-6' dense filled v-model='mbTags' label='Genre tags (comma separated)' :disable='!mbRecordingId'></q-input>
                </div>

                <div class='text-uppercase text-primary text-weight-medium q-mt-md q-mb-xs'>Release</div>
                <q-input dense filled v-model='mbBarcode' label='Barcode (GTIN)' :disable='!mbReleaseId'></q-input>
                <div v-if='!mbReleaseId' class='text-caption text-grey-6 q-mt-xs'>
                    No MusicBrainz release ID in this file. Use MusicBrainz Lookup first. The barcode needs it.
                </div>

                <div class='text-caption text-grey-6 q-mt-sm'>
                    Tags are added as upvotes on the recording. ISRCs and barcodes go to the MusicBrainz edit queue.
                </div>
                <div v-if='mbError' class='text-body2 text-red q-mt-sm'>{{mbError}}</div>
            </q-card-section>
            <q-card-section class='row justify-end q-gutter-sm'>
                <q-btn flat color='red' @click='mbSubmitOpen = false' label='Close' :disable='mbSubmitBusy'></q-btn>
                <q-btn push color='primary' text-color='black' class='text-weight-medium' @click='musicBrainzSubmit' label='Submit' :loading='mbSubmitBusy' :disable='mbSubmitBusy'></q-btn>
            </q-card-section>
        </q-card>
    </q-dialog>

</div>
</template>

<script lang='ts' setup>
import TagField from '../components/TagField.vue';
import AddAlbumArt from '../components/AddAlbumArt.vue';
import draggable from 'vuedraggable';
import { ABSTRACTIONS } from '../scripts/tags';
import { computed, onDeactivated, onMounted, ref } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useQuasar } from 'quasar';
import ManualTag from '../components/ManualTag.vue';
import TagEditorAlbumArt from '../components/TagEditorAlbumArt.vue';

const $1t = get1t();
const $q = useQuasar();
const mobile = computed(() => $q.screen.lt.md);
const path = ref($1t.settings.value.path);
const files = ref<any[]>([]);
const originalFiles = ref<any[]>([]);
const file = ref<any>(undefined);
const filter = ref<any>(undefined);
const changes = ref<any[]>([]);
const newTag = ref<any>(undefined);
const albumArt = ref<any>(undefined);
const showAlbumArt = ref(false);
const addAlbumArtDialog = ref(false);
const customList = ref($1t.settings.value.tagEditorCustom);
const id3v24 = ref(false);
const manualTagPath = ref<string | undefined>(undefined);
const picardLookupOpen = ref(false);
const picardQuery = ref('');
const picardResults = ref<any[]>([]);
const picardSearchBusy = ref(false);
const picardLoadBusy = ref(false);
const mbSubmitOpen = ref(false);
const mbSubmitBusy = ref(false);
const mbUsername = ref('');
const mbToken = ref('');
const mbIsrc = ref('');
const mbTags = ref('');
const mbBarcode = ref('');
const mbError = ref('');


function loadFiles(f?: string) {
    $1t.send('tagEditorFolder', {path: path.value, subdir: f});
}

function browse() {
    $1t.browse('te', path.value);
}

function loadFile(path: string) {
    // Autosave
    if (file.value && $1t.settings.value.tagEditorAutosave) {
        save();
    }
    changes.value = [];

    // Will be joined in backend
    $1t.send('tagEditorLoad', {path});
    if ($1t.settings.value.tagEditorPlayer)
        $1t.player.value.loadTrack(path);
}

// If file is currently open
function isSelected(path: string) {
    if (!file.value) return false;
    return file.value.path == path;
}

function applyFilter(v: string) {
    filter.value = v;
    if (!filter.value || filter.value.trim().length == 0) {
        files.value = originalFiles.value;
        return;
    }
    files.value = originalFiles.value.filter(f => f.filename.toLowerCase().includes(filter.value));
}


/*
    Custom list
*/

// Vue draggable file drag process
function onFileDrag(e: any) {
    if (e.added) {
        if (e.added.element.dir || e.added.element.playlist) {
            $1t.send('tagEditorFolder', {path: path.value, subdir: e.added.element.filename, recursive: true});
            // Don't copy
            customList.value.splice(e.added.newIndex, 1);
        } else {
            // Duplicate
            if (!customList.value.find((i) => i == e.added.element.path)) 
                customList.value.splice(e.added.newIndex, 1, e.added.element.path);
            else 
                customList.value.splice(e.added.newIndex, 1);
        }
    }
    // Read again
    if (e.removed) {
        files.value.splice(e.removed.oldIndex, 0, e.removed.element);
    }
    saveSettings();
}

// Allow only one way drag
function onFileMove(e: any) {
    if (e.relatedContext.component.$el.id == 'fileList') return false;
}
function removeCustom(i: string) {
    customList.value.splice(customList.value.indexOf(i), 1);
    saveSettings();
}

// Get filename from path
function filename(path: string) {
    path = path.toString();
    if (path.trim().startsWith('/')) {
        let s = path.split('/');
        return s[s.length - 1];
    }
    let s = path.split('\\');
    return s[s.length - 1];
}
function clearCustom() {
    customList.value = [];
    saveSettings();
}

/*
    Text Tags
*/

// Delete tag
function removeTag(tag: string) {
    delete file.value.tags[tag];
    // Drop pending changes for this tag
    changes.value = changes.value.filter((c) => !((c.type == 'raw' || c.type == 'remove') && c.tag == tag));
    syncPicardFromRaw(tag, undefined);
    changes.value.push({
        type: 'remove',
        tag: tag
    })
}

// Create new tag
function addNewTag() {
    if (!newTag.value) return;
    if (file.value.tags[newTag.value]) {
        $q.notify({
            message: "Tag already exists!",
            timeout: 2000,
            position: 'top-right'
        });
        return;
    }
    // Remove removal of tag
    let i = changes.value.findIndex((c) => c.type == 'remove' && c.tag == newTag.value);
    if (i > -1) changes.value.splice(i, 1);

    file.value.tags[newTag.value] = '';
    changes.value.push({
        type: 'raw',
        tag: newTag.value,
        value: []
    });
}

function onChange(tag: string) {
    let value = file.value.tags[tag]
    // Update matching Picard fields and drop their pending changes
    syncPicardFromRaw(tag, value);
    // Split only for tags, MP3 write to single tag as id3 separator
    if (file.value.format != 'mp3') {
        value = value.split(',');
    } else {
        value = [value];
    }
    // Generate change
    changes.value = changes.value.filter((c) => !(c.type == 'remove' && c.tag == tag));
    let index = changes.value.findIndex((c) => c.type == 'raw' && c.tag == tag);
    if (index != -1) {
        changes.value[index].value = value; 
    } else {
        changes.value.push({
            type: 'raw',
            tag: tag,
            value: value
        });
    }
}

/*
    Picard metadata
*/
// Raw tags that store a number and a total in one value
const PICARD_COMBINED_TAGS: any = {
    TRCK: ['tracknumber', 'totaltracks'],
    TPOS: ['discnumber', 'totaldiscs'],
    trkn: ['tracknumber', 'totaltracks'],
    disk: ['discnumber', 'totaldiscs']
};

// Fields filled by MusicBrainz lookup. Other fields stay as they are.
const PICARD_LOOKUP_FIELDS = [
    'title', 'artist', 'album', 'albumartist',
    'tracknumber', 'totaltracks', 'discnumber', 'totaldiscs',
    'date', 'originaldate', 'genre', 'label', 'catalognumber', 'barcode',
    'asin', 'media', 'releasestatus', 'releasetype', 'releasecountry', 'isrc',
    'musicbrainz_recordingid', 'musicbrainz_trackid', 'musicbrainz_albumid',
    'musicbrainz_releasegroupid', 'musicbrainz_artistid',
    'musicbrainz_albumartistid', 'musicbrainz_workid'
];

function picardValue(id: string) {
    if (!file.value) return '';
    const f = (file.value.picard ?? []).find((x: any) => x.id == id);
    return f ? f.value : '';
}

// MusicBrainz IDs used for submissions
const mbRecordingId = computed(() => picardValue('musicbrainz_recordingid').trim());
const mbReleaseId = computed(() => picardValue('musicbrainz_albumid').trim());

function removePicardChange(id: string) {
    const i = changes.value.findIndex((c) => c.type == 'picard' && c.field == id);
    if (i != -1) changes.value.splice(i, 1);
}

// Raw tag edit: update Picard fields and drop their pending changes
function syncPicardFromRaw(tag: string, value: string | undefined) {
    if (!file.value || tag == 'UFID') return;
    const raw = value ?? '';
    const combined = PICARD_COMBINED_TAGS[tag];
    const fields = (file.value.picard ?? []).filter((f: any) => f.tag == tag);
    for (const f of fields) {
        if (combined) {
            const parts = raw.split('/');
            f.value = f.id == combined[0] ? (parts[0] ?? '').trim() : (parts[1] ?? '').trim();
        } else {
            f.value = raw;
        }
        removePicardChange(f.id);
    }
}

function onPicardChange(id: string) {
    if (!file.value) return;
    const f = (file.value.picard ?? []).find((x: any) => x.id == id);
    if (!f) return;
    removePicardChange(id);
    changes.value.push({
        type: 'picard',
        field: id,
        value: f.value
    });
    // Keep the raw tag view in sync
    if (!f.tag || f.tag == 'UFID') return;
    const combined = PICARD_COMBINED_TAGS[f.tag];
    if (combined) {
        const number = picardValue(combined[0]);
        const total = picardValue(combined[1]);
        const raw = number && total ? `${number}/${total}` : number ? number : total ? `0/${total}` : '';
        if (raw === '') delete file.value.tags[f.tag];
        else file.value.tags[f.tag] = raw;
        return;
    }
    if (f.value === '') delete file.value.tags[f.tag];
    else file.value.tags[f.tag] = f.value;
}

function openPicardLookup() {
    if (!file.value) return;
    picardResults.value = [];
    const title = picardValue('title');
    const artist = picardValue('artist');
    const esc = (s: string) => s.replace(/"/g, '\\"');
    if (title && artist) picardQuery.value = `recording:"${esc(title)}" AND artist:"${esc(artist)}"`;
    else if (title) picardQuery.value = `recording:"${esc(title)}"`;
    else picardQuery.value = `${title} ${artist}`.trim();
    picardLookupOpen.value = true;
    if (picardQuery.value)
        picardSearch();
}

/*
    Submit to MusicBrainz
*/
function openMusicBrainzSubmit() {
    if (!file.value) return;
    mbUsername.value = $1t.settings.value.musicbrainzUsername ?? '';
    mbToken.value = $1t.settings.value.musicbrainzToken ?? '';
    mbIsrc.value = picardValue('isrc');
    mbTags.value = picardValue('genre');
    mbBarcode.value = picardValue('barcode');
    mbError.value = '';
    mbSubmitOpen.value = true;
}

function splitCommaList(value: string) {
    return value.split(',').map((v) => v.trim()).filter((v) => v.length > 0);
}

function musicBrainzSubmit() {
    if (!file.value || mbSubmitBusy.value) return;
    const username = mbUsername.value.trim();
    const token = mbToken.value.trim();
    const isrcs = splitCommaList(mbIsrc.value);
    const tags = splitCommaList(mbTags.value);
    const barcode = mbBarcode.value.trim();
    mbError.value = '';
    if (!username || !token) {
        mbError.value = 'Enter your MusicBrainz username and token.';
        return;
    }
    if ((isrcs.length > 0 || tags.length > 0) && !mbRecordingId.value) {
        mbError.value = 'This file has no MusicBrainz recording ID. Use MusicBrainz Lookup first.';
        return;
    }
    if (barcode && !mbReleaseId.value) {
        mbError.value = 'This file has no MusicBrainz release ID. Use MusicBrainz Lookup first.';
        return;
    }
    if (isrcs.length == 0 && tags.length == 0 && !barcode) {
        mbError.value = 'Nothing to submit. Add an ISRC, genre tags or a barcode first.';
        return;
    }
    $1t.settings.value.musicbrainzUsername = username;
    $1t.settings.value.musicbrainzToken = token;
    $1t.saveSettings(false);
    mbSubmitBusy.value = true;
    $1t.send('tagEditorMusicBrainzSubmit', {
        recordingId: mbRecordingId.value || null,
        releaseId: mbReleaseId.value || null,
        isrcs,
        tags,
        barcode: barcode || null,
        username,
        token
    });
}

function picardSearch() {
    if (!file.value || picardSearchBusy.value || picardLoadBusy.value) return;
    picardResults.value = [];
    picardSearchBusy.value = true;
    $1t.send('tagEditorPicardSearch', { query: picardQuery.value });
}

function loadPicardResult(r: any) {
    if (!file.value || picardLoadBusy.value) return;
    picardLoadBusy.value = true;
    $1t.send('tagEditorPicardLoad', {
        releaseId: r.releaseId,
        recordingId: r.recordingId,
        trackId: r.trackId ?? null
    });
}

function applyPicardResult(e: any) {
    if (!file.value) return;
    const fields = e.fields ?? {};
    // Replace all lookup fields. Fields missing in the result are cleared.
    for (const f of (file.value.picard ?? [])) {
        if (!PICARD_LOOKUP_FIELDS.includes(f.id)) continue;
        f.value = Object.prototype.hasOwnProperty.call(fields, f.id) ? (fields[f.id] ?? '') : '';
        onPicardChange(f.id);
    }
    if (e.cover && e.cover.data) {
        // Remove the old front cover first (needed for MP4)
        if ((file.value.images ?? []).some((i: any) => i.kind == 'CoverFront')) {
            if (!changes.value.some((c) => c.type == 'removePicture' && c.kind == 'CoverFront')) {
                changes.value.push({ type: 'removePicture', kind: 'CoverFront' });
            }
        }
        addAlbumArt({
            mime: e.cover.mime || 'image/jpeg',
            data: e.cover.data,
            kind: 'CoverFront',
            description: 'Cover'
        });
    }
    picardLookupOpen.value = false;
    $q.notify({
        message: 'MusicBrainz metadata loaded. Click Save to write tags.',
        timeout: 4000,
        position: 'top-right'
    });
}

/*
    Album Art
*/

// Add new album art
function addAlbumArt(data: any) {
    // Find old image
    file.value.images = file.value.images.filter((i: any) => i.kind != data.kind);
    changes.value = changes.value.filter((c) => c.type != 'addPictureBase64' || c.kind != data.kind);

    // Add
    changes.value.push({
        type: 'addPictureBase64',
        mime: data.mime,
        data: data.data,
        kind: data.kind,
        description: data.description
    });
    data.data = `data:${data.mime};base64,${data.data}`;
    file.value.images.push(data);
}

// Delete album art
function removeArt(i: number) {
    let kind = file.value.images[i].kind;
    file.value.images.splice(i, 1);
    //Remove newly added image
    let index = changes.value.findIndex((c) => c.type == "addPictureBase64" && c.kind == kind);
    if (index != -1) {
        changes.value.splice(index, 1);
        return;
    }
    changes.value.push({
        type: 'removePicture',
        kind
    });
}

/*
    ID3 Comments
*/

// Generate new change for ID3 comments
function id3CommentsChange() {
    let i = changes.value.findIndex((c) => c.type == 'id3Comments');
    if (i > -1) {
        changes.value.splice(i, 1);
    }
    changes.value.push({
        type: 'id3Comments',
        comments: file.value.id3.comments
    });
}

function addID3Comment() {
    file.value.id3.comments.push({
        lang: "eng",
        description: "",
        text: ""
    });
    id3CommentsChange();
}

function removeID3Comment(i: number) {
    file.value.id3.comments.splice(i, 1);
    id3CommentsChange();
}


/*
    ID3 Unsynchronized lyrics
*/
function id3USLTChange() {
    let i = changes.value.findIndex((c) => c.type == 'id3UnsynchronizedLyrics');
    if (i > -1) changes.value.splice(i, 1);
    changes.value.push({
        type: 'id3UnsynchronizedLyrics',
        lyrics: file.value.id3.unsync_lyrics
    });
}
function removeID3USLT(i: number) {
    file.value.id3.unsync_lyrics.splice(i, 1);
    id3USLTChange();
}
function addID3USLT() {
    file.value.id3.unsync_lyrics.push({
        lang: 'eng',
        description: '',
        text: ''
    });
    id3USLTChange();
}

/*
    ID3 Popularimeter
*/

function id3POPMChange() {
    // Remove existing popm changes
    let i = changes.value.findIndex((c) => c.type == 'id3Popularimeter');
    if (i > -1) changes.value.splice(i, 1);
    i = changes.value.findIndex((c) => c.type == "remove" && c.tag == "POPM");
    if (i > -1) changes.value.splice(i, 1);
    // Add new changes
    if (file.value.id3.popularimeter) {
        file.value.id3.popularimeter.counter = parseInt(file.value.id3.popularimeter.counter.toString());
        changes.value.push({
            type: 'id3Popularimeter',
            popm: file.value.id3.popularimeter
        });
    } else {
        changes.value.push({
            type: 'remove',
            tag: 'POPM'
        });
    }
}
function addPOPM() {
    file.value.id3.popularimeter = {
        email: "no@email",
        rating: 0,
        counter: 0
    }
    id3POPMChange();
}
function removePOPM() {
    file.value.id3.popularimeter = null;
    id3POPMChange();
}


/*
    Saving and backend
*/

// Mobile: return from the tags back to the file list
function backToFiles() {
    if (file.value && $1t.settings.value.tagEditorAutosave) save();
    file.value = undefined;
}

// Save to file
function save() {
    $1t.send('tagEditorSave', {
        changes: {
            path: file.value.path, 
            changes: changes.value,
            separators: {id3: ', ', vorbis: null, mp4: ', '},
            id3v24: id3v24.value
        }
    });
    changes.value = [];
}

function saveSettings() {
    $1t.settings.value.path = path.value;
    $1t.settings.value.tagEditorCustom = customList.value;
    $1t.saveSettings(false);
}

// Websocket callback
function wsCallback(e: any) {
    switch (e.action) {
        case 'browse':
            path.value = e.path;
            loadFiles();
            break;
        case 'tagEditorFolder':
            if (e.recursive) {
                // Add dir to custom list
                let files = customList.value.concat(e.files.sort((a: any, b: any) => {
                    return a.filename.toLowerCase().localeCompare(b.filename.toLowerCase());
                }).map((f: any) => f.path));
                // Deduplicate
                customList.value = [... new Set(files)];
            } else {
                path.value = e.path;
                //Dirs first and sort
                originalFiles.value = e.files.sort((a: any, b: any) => {
                    if (a.dir && !b.dir) return -1;
                    if (b.dir && !a.dir) return 1;
                    return a.filename.toLowerCase().localeCompare(b.filename.toLowerCase());
                });
                applyFilter(filter.value);
            }
            saveSettings();
            break;
        case 'tagEditorLoad':
            file.value = e.data;
            break;
        case 'tagEditorSave':
            $q.notify({
                message: 'Tags written!',
                timeout: 4000,
                position: 'top-right'
            });
            break;
        case 'tagEditorPicardSearch':
            picardSearchBusy.value = false;
            picardResults.value = e.results ?? [];
            if (e.error) {
                $q.notify({
                    message: 'MusicBrainz search failed: ' + e.error,
                    timeout: 5000,
                    position: 'top-right'
                });
            }
            break;
        case 'tagEditorPicardLoad':
            picardLoadBusy.value = false;
            if (e.error) {
                $q.notify({
                    message: 'MusicBrainz lookup failed: ' + e.error,
                    timeout: 5000,
                    position: 'top-right'
                });
                break;
            }
            applyPicardResult(e);
            break;
        case 'tagEditorMusicBrainzSubmit': {
            mbSubmitBusy.value = false;
            if (e.error) {
                mbError.value = e.error;
                break;
            }
            const r = e.result ?? {};
            const parts: string[] = [];
            if (r.tags) parts.push(`${r.tags} tag${r.tags == 1 ? '' : 's'}`);
            if (r.isrcs) parts.push(`${r.isrcs} ISRC${r.isrcs == 1 ? '' : 's'}`);
            if (r.barcode) parts.push('barcode');
            if (r.errors && r.errors.length > 0) {
                mbError.value = r.errors.join(' ');
                if (parts.length > 0) {
                    $q.notify({
                        message: 'Submitted to MusicBrainz: ' + parts.join(', '),
                        timeout: 4000,
                        position: 'top-right'
                    });
                }
                break;
            }
            mbSubmitOpen.value = false;
            $q.notify({
                message: parts.length > 0 ? 'Submitted to MusicBrainz: ' + parts.join(', ') : 'Nothing was submitted',
                timeout: 4000,
                position: 'top-right'
            });
            break;
        }
        // Internal callback
        case '_tagEditorSave':
            save();
            break;
        default: 
            console.log(e);
            break;
    }
}

const tagFormat = computed(() => {
    if (!file.value) return null;
    if (file.value.format == 'flac' || file.value.format == 'ogg') return 'vorbis';
    if (file.value.format == 'mp4') return 'mp4';
    return 'id3';
});

// Filter used types
const albumArtTypes = computed(() => {
    let types = ["CoverFront", "CoverBack", "Other", "Artist", "Icon", "OtherIcon", 
        "Leaflet", "Media", "LeadArtist", "Conductor", "Band", "Composer", "Lyricist", 
        "RecordingLocation", "DuringRecording", "DuringPerformance", "ScreenCapture", 
        "BrightFish", "Illustration", "BandLogo", "PublisherLogo"];
    if (!file.value) return types;
    return types.filter((t) => file.value.images.find((i: any) => i.kind == t) ? false : true);
});

const POPMLabel = computed(() => {
    let v = file.value.id3.popularimeter.rating;
    let stars = Math.ceil(v / 51);
    if (stars == 0) stars = 1;
    return `${v} (${stars}⭐)`;
});

// Register callback
onMounted(() => {
    $1t.onTagEditorEvent = wsCallback;
    loadFiles();

    // Load QT track
    if ($1t.quickTag.value.toTagEditor) {
        loadFile($1t.quickTag.value.toTagEditor);
        $1t.quickTag.value.toTagEditor = undefined;
    } else if ($1t.quickTag.value.track.tracks.length == 1) {
        loadFile($1t.quickTag.value.track.tracks[0].path);
    }
})

// Unregister
onDeactivated(() => {
    $1t.onTagEditorEvent = () => {};
})

</script>

<style>
.te-file {
    padding: 2px;
    padding-left: 4px;
    border-radius: 8px;
    text-overflow: ellipsis;
    white-space: nowrap;
    overflow: hidden;
}
.te-file:hover {
    background-color: #111312;
}
.path-display {
    text-overflow: ellipsis;
    white-space: nowrap;
    overflow: hidden;
    direction: rtl;
    text-align: left;
}
.albumart {
    min-width: 128px;
    width: 128px;
    max-width: 128px;
    border-radius: 8px;
}
.albumart-container {
    display: flex;
    width: 180px;
}
.separator {
    width: 2px; 
    margin-left: -17px; 
    position: absolute; 
    height: 100%;
}

/* Mobile / touch layout: one pane at a time (files, then tags) */
@media (max-width: 1023px) {
    .te-browser,
    .te-tags {
        flex: 0 0 100% !important;
        max-width: 100% !important;
        width: 100%;
    }

    .te-browser {
        padding: 10px 12px !important;
    }

    .te-mobile-bar {
        position: sticky;
        top: 0;
        z-index: 5;
        min-height: 48px;
        padding: 0 6px;
        background: #181818;
        border-bottom: 1px solid #2c2c2c;
    }

    .te-mobile-bar .q-btn {
        min-height: 44px;
        font-size: 14px;
    }

    .te-filename {
        display: none;
    }

    .te-tags-content {
        padding: 0 12px 96px !important;
    }

    /* Picard fields, all tags and the add tag row: label above the field */
    .te-row-stack {
        flex-wrap: wrap;
    }

    .te-row-label {
        flex: 0 0 100% !important;
        max-width: 100% !important;
        margin: 0 0 2px !important;
        padding: 0 2px !important;
        font-size: 13px;
    }

    .te-row-input {
        flex: 1 1 100px !important;
        max-width: none !important;
        min-width: 0;
        width: auto;
    }

    .te-row-delete {
        flex: 0 0 40px !important;
        max-width: 40px !important;
        padding: 0 !important;
        display: flex;
        justify-content: center;
        align-items: center;
    }

    .te-row-delete .q-btn {
        min-width: 40px;
        min-height: 40px;
        font-size: 22px;
    }

    /* ID3 comment rows: language + description + delete, then text */
    .te-row-comment {
        flex-wrap: wrap;
        align-items: center;
        row-gap: 4px;
    }

    .te-comment-lang {
        flex: 0 0 78px !important;
        max-width: 78px !important;
    }

    .te-comment-desc {
        flex: 1 1 0 !important;
        max-width: none !important;
        padding-left: 6px !important;
    }

    .te-row-comment .te-row-delete {
        order: 3;
    }

    .te-comment-text {
        order: 4;
        flex: 1 1 100% !important;
        max-width: 100% !important;
        padding-left: 0 !important;
    }

    /* USLT rows */
    .te-row-uslt {
        flex-wrap: wrap;
        align-items: center;
        row-gap: 4px;
    }

    .te-uslt-lang {
        flex: 0 0 82px !important;
        max-width: 82px !important;
    }

    .te-uslt-desc {
        flex: 1 1 0 !important;
        max-width: none !important;
        padding-left: 6px !important;
    }

    /* POPM row */
    .te-row-popm {
        flex-wrap: wrap;
        align-items: center;
        row-gap: 4px;
    }

    .te-popm-email {
        flex: 1 1 0 !important;
        max-width: none !important;
    }

    .te-row-popm .te-row-delete {
        order: 2;
    }

    .te-popm-count {
        order: 3;
        flex: 0 0 112px !important;
        max-width: 112px !important;
        padding-left: 0 !important;
    }

    .te-popm-slider {
        order: 4;
        flex: 1 1 100px !important;
        max-width: none !important;
        padding-left: 8px !important;
    }

    /* MusicBrainz Lookup dialog */
    .te-picard-card {
        min-width: 0 !important;
        max-width: 94vw !important;
        width: 94vw;
    }

    .te-picard-search {
        row-gap: 6px;
    }

    .te-picard-input,
    .te-picard-btn {
        flex: 0 0 100% !important;
        max-width: 100% !important;
    }

    .te-picard-btn .q-btn {
        min-height: 44px;
        font-size: 14px;
    }

    .te-art-preview {
        max-width: 88vw !important;
    }

    .te-save-btns .q-btn {
        min-height: 44px;
        font-size: 14px;
        padding: 0 20px;
    }
}
</style>