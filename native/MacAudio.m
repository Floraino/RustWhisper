#import <Foundation/Foundation.h>
#import <AVFoundation/AVFoundation.h>
#import <CoreAudio/CoreAudio.h>
#import <CoreAudio/AudioHardwareTapping.h>
#import <CoreAudio/CATapDescription.h>
#import <dispatch/dispatch.h>
#include <stdbool.h>

static AudioObjectPropertyAddress address(AudioObjectPropertySelector key) {
    return (AudioObjectPropertyAddress){key, kAudioObjectPropertyScopeGlobal,
                                       kAudioObjectPropertyElementMain};
}

static bool readValue(AudioObjectID object, AudioObjectPropertySelector key, void *value, UInt32 size) {
    AudioObjectPropertyAddress a = address(key);
    UInt32 n = size;
    return !AudioObjectGetPropertyData(object, &a, 0, NULL, &n, value) && n == size;
}

static NSString *readString(AudioObjectID object, AudioObjectPropertySelector key) {
    CFStringRef text = NULL;
    if (!readValue(object, key, &text, sizeof(text))) return nil;
    return CFBridgingRelease(text);
}

static NSData *objects(AudioObjectPropertySelector key) {
    AudioObjectPropertyAddress a = address(key);
    UInt32 n = 0;
    if (AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &a, 0, NULL, &n)
        || n % sizeof(AudioObjectID) || n > (1 << 20)) return nil;
    NSMutableData *data = [NSMutableData dataWithLength:n];
    if (n && !readValue(kAudioObjectSystemObject, key, data.mutableBytes, n)) return nil;
    return data;
}

// A sondagem de uso não abre o microfone nem requer acesso às amostras.
int32_t rw_active_inputs(uint32_t *pids, size_t capacity) {
    @autoreleasepool {
        NSData *list = objects(kAudioHardwarePropertyProcessObjectList);
        if (!list) return -1;
        const AudioObjectID *ids = list.bytes;
        size_t count = 0;
        for (size_t i = 0; i < list.length / sizeof(*ids); i++) {
            UInt32 active = 0;
            pid_t pid = 0;
            if (readValue(ids[i], kAudioProcessPropertyIsRunningInput, &active, sizeof(active))) {
                if (!active) continue;
                // O CoreSpeech também acompanha reprodução comum de áudio.
                if ([readString(ids[i], kAudioProcessPropertyBundleID)
                        isEqualToString:@"com.apple.CoreSpeech"]) continue;
                if (!readValue(ids[i], kAudioProcessPropertyPID, &pid, sizeof(pid))) pid = 0;
            }
            if (count == capacity) return -1;
            pids[count++] = pid > 0 ? (uint32_t)pid : 0;
        }
        return (int32_t)count;
    }
}

bool rw_mic_authorize(void) {
    @autoreleasepool {
        AVAuthorizationStatus status = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
        if (status != AVAuthorizationStatusNotDetermined) return status == AVAuthorizationStatusAuthorized;
        if (NSThread.isMainThread) return false;
        dispatch_semaphore_t ready = dispatch_semaphore_create(0);
        __block bool allowed = false;
        [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL granted) {
            allowed = granted;
            dispatch_semaphore_signal(ready);
        }];
        if (dispatch_semaphore_wait(ready, dispatch_time(DISPATCH_TIME_NOW, 60 * NSEC_PER_SEC))) return false;
        return allowed;
    }
}

// CPAL fornece o nome da saída, mas não expõe seu AudioObjectID.
static AudioDeviceID outputNamed(NSString *name) {
    NSData *list = objects(kAudioHardwarePropertyDevices);
    const AudioObjectID *ids = list.bytes;
    AudioDeviceID result = 0;
    AudioObjectPropertyAddress streams = address(kAudioDevicePropertyStreams);
    streams.mScope = kAudioObjectPropertyScopeOutput;
    for (size_t i = 0; i < list.length / sizeof(*ids); i++) {
        UInt32 size = 0;
        if (AudioObjectGetPropertyDataSize(ids[i], &streams, 0, NULL, &size) || !size) continue;
        if (![readString(ids[i], kAudioObjectPropertyName) isEqualToString:name]) continue;
        if (result) return 0;
        result = ids[i];
    }
    return result;
}

static bool alive(AudioDeviceID device) {
    UInt32 ok = 0;
    return readValue(device, kAudioDevicePropertyDeviceIsAlive, &ok, sizeof(ok)) && ok;
}

static AudioDeviceID defaultDevice(void) {
    AudioDeviceID device = 0;
    if (!readValue(kAudioObjectSystemObject, kAudioHardwarePropertyDefaultOutputDevice,
                   &device, sizeof(device))) return 0;
    return device;
}

@interface RWAudioTap : NSObject {
@public
    AudioObjectID tap;
    AudioDeviceID device, output;
    bool useDefault;
    AudioDeviceIOProcID proc;
    dispatch_queue_t queue;
    const void *context;
    UInt32 rate, channels;
}
@end

@implementation RWAudioTap
- (void)dealloc {
    if (device) AudioHardwareDestroyAggregateDevice(device);
    if (tap) AudioHardwareDestroyProcessTap(tap);
}
@end

static bool sameFormat(RWAudioTap *t) {
    AudioStreamBasicDescription format = {0};
    return readValue(t->tap, kAudioTapPropertyFormat, &format, sizeof(format))
        && format.mFormatID == kAudioFormatLinearPCM && (format.mFormatFlags & kAudioFormatFlagIsFloat)
        && format.mBitsPerChannel == 32 && format.mSampleRate == t->rate
        && format.mChannelsPerFrame == t->channels;
}

void *rw_tap_open(const char *output, bool useDefault, uint32_t *rate, uint32_t *channels) {
    @autoreleasepool {
        RWAudioTap *t = [RWAudioTap new];
        NSString *name = [NSString stringWithUTF8String:output];
        t->useDefault = useDefault;
        t->output = useDefault ? defaultDevice() : outputNamed(name);
        if (!t->output || !alive(t->output)
            || ![readString(t->output, kAudioObjectPropertyName) isEqualToString:name]) return NULL;
        NSString *uid = readString(t->output, kAudioDevicePropertyDeviceUID);
        if (!uid.length) return NULL;
        // shortcut: usar o primeiro fluxo da saída até suportar interfaces de estúdio com vários fluxos.
        CATapDescription *desc = [[CATapDescription alloc] initExcludingProcesses:@[]
                                                                   andDeviceUID:uid withStream:0];
        desc.name = @"RustWhisper";
        desc.UUID = NSUUID.UUID;
        [desc setPrivate:YES];
        desc.muteBehavior = CATapUnmuted;
        if (!desc || AudioHardwareCreateProcessTap(desc, &t->tap) || !t->tap) return NULL;
        NSString *tapUID = readString(t->tap, kAudioTapPropertyUID);
        if (!tapUID.length) return NULL;

        // Somente o tap na entrada. Incluir o hardware de saída poderia trazer
        // também os canais de microfone de um fone com entrada e saída.
        NSDictionary *spec = @{
            @kAudioAggregateDeviceNameKey: @"RustWhisper",
            @kAudioAggregateDeviceUIDKey: NSUUID.UUID.UUIDString,
            @kAudioAggregateDeviceIsPrivateKey: @YES,
            @kAudioAggregateDeviceSubDeviceListKey: @[],
            @kAudioAggregateDeviceTapListKey: @[@{@kAudioSubTapUIDKey: tapUID}],
            @kAudioAggregateDeviceTapAutoStartKey: @NO,
        };
        if (AudioHardwareCreateAggregateDevice((__bridge CFDictionaryRef)spec, &t->device)
            || !t->device) return NULL;
        for (int i = 0; !alive(t->device); i++) {
            if (i == 20) return NULL;
            [NSThread sleepForTimeInterval:0.1];
        }
        AudioStreamBasicDescription format = {0};
        if (!readValue(t->tap, kAudioTapPropertyFormat, &format, sizeof(format))
            || !(format.mSampleRate >= 8000 && format.mSampleRate <= 384000)) return NULL;
        *rate = t->rate = (UInt32)format.mSampleRate;
        *channels = t->channels = format.mChannelsPerFrame;
        if (!sameFormat(t)) return NULL;
        return (__bridge_retained void *)t;
    }
}

typedef void (*Samples)(const void *, const float *, size_t);

static void deliver(const AudioBufferList *input, UInt32 channels, const void *ctx, Samples write) {
    if (!input || !input->mNumberBuffers) return;
    const AudioBuffer *buffers = input->mBuffers;
    UInt32 size = buffers[0].mDataByteSize;
    if (!size) return;
    if (size % sizeof(float) || !buffers[0].mData) return write(ctx, NULL, 0);
    if (input->mNumberBuffers == 1 && buffers[0].mNumberChannels == channels)
        return write(ctx, buffers[0].mData, size / sizeof(float));

    // Drivers com canais separados. Intercalar em lotes sem alocar no callback.
    if (input->mNumberBuffers != channels) return write(ctx, NULL, 0);
    for (UInt32 c = 0; c < channels; c++)
        if (!buffers[c].mData || buffers[c].mNumberChannels != 1 || buffers[c].mDataByteSize != size)
            return write(ctx, NULL, 0);
    float block[1024];
    size_t used = 0;
    for (size_t i = 0; i < size / sizeof(float); i++) {
        if (used + channels > 1024) {
            write(ctx, block, used);
            used = 0;
        }
        for (UInt32 c = 0; c < channels; c++) block[used++] = ((const float *)buffers[c].mData)[i];
    }
    write(ctx, block, used);
}

int32_t rw_tap_start(void *handle, const void *ctx, Samples write) {
    @autoreleasepool {
        RWAudioTap *t = (__bridge RWAudioTap *)handle;
        t->queue = dispatch_queue_create("RustWhisper.audio", DISPATCH_QUEUE_SERIAL);
        t->context = ctx;
        OSStatus status = AudioDeviceCreateIOProcIDWithBlock(&t->proc, t->device, t->queue,
            ^(const AudioTimeStamp *now, const AudioBufferList *input, const AudioTimeStamp *inputTime,
              AudioBufferList *output, const AudioTimeStamp *outputTime) {
                (void)now; (void)inputTime; (void)output; (void)outputTime;
                if (t->context) deliver(input, t->channels, t->context, write);
            });
        if (status || !t->proc) return status == kAudioDevicePermissionsError ? -1 : 0;

        // O sistema pode entregar silêncio mesmo sem autorização. Confirmar
        // reaplicando a descrição atual do tap, sem alterar a saída ou o volume.
        AudioObjectPropertyAddress key = address(kAudioTapPropertyDescription);
        CFTypeRef description = NULL;
        if (!readValue(t->tap, key.mSelector, &description, sizeof(description)) || !description) return -1;
        status = AudioObjectSetPropertyData(t->tap, &key, 0, NULL, sizeof(description), &description);
        CFRelease(description);
        if (status) return -1;
        status = AudioDeviceStart(t->device, t->proc);
        if (status == kAudioDevicePermissionsError) return -1;
        return status == noErr ? 1 : 0;
    }
}

bool rw_tap_valid(void *handle) {
    RWAudioTap *t = (__bridge RWAudioTap *)handle;
    return (!t->useDefault || defaultDevice() == t->output)
        && alive(t->device) && alive(t->output) && sameFormat(t);
}

void rw_tap_close(void *handle) {
    @autoreleasepool {
        RWAudioTap *t = (__bridge_transfer RWAudioTap *)handle;
        if (t->proc) {
            AudioDeviceStop(t->device, t->proc);
            AudioDeviceDestroyIOProcID(t->device, t->proc);
        }
        // A fila Rust só pode ser liberada depois que o último bloco sair.
        if (t->queue) dispatch_sync(t->queue, ^{ t->context = NULL; });
    }
}
