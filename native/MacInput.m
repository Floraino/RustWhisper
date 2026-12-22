#import <Cocoa/Cocoa.h>
#import <Carbon/Carbon.h>
#import <ApplicationServices/ApplicationServices.h>
#import <ServiceManagement/ServiceManagement.h>
#include <stdbool.h>
#include <unistd.h>

static bool loginLaunch;
static bool loginEvent(void) {
    NSAppleEventDescriptor *event = NSAppleEventManager.sharedAppleEventManager.currentAppleEvent;
    return event.eventID == kAEOpenApplication &&
        [event paramDescriptorForKeyword:keyAEPropData].enumCodeValue == keyAELaunchedAsLogInItem;
}

void rw_input_launch(void) {
    @autoreleasepool {
        [NSNotificationCenter.defaultCenter addObserverForName:NSApplicationDidFinishLaunchingNotification
            object:nil queue:nil usingBlock:^(NSNotification *note) {
                loginLaunch = loginEvent();
            }];
    }
}

bool rw_input_at_login(void) { return loginLaunch || loginEvent(); }

void rw_input_reopen(void) {
    @autoreleasepool {
        [NSDistributedNotificationCenter.defaultCenter postNotificationName:@"org.rustwhisper.OpenPanel"
            object:nil userInfo:nil deliverImmediately:YES];
    }
}

int32_t rw_input_startup(int32_t change) {
    SMAppService *service = SMAppService.mainAppService;
    if (change == 0 && service.status != SMAppServiceStatusNotRegistered &&
        ![service unregisterAndReturnError:NULL]) return -1;
    if (change == 1 && service.status == SMAppServiceStatusNotRegistered &&
        ![service registerAndReturnError:NULL]) return -1;
    switch (service.status) {
        case SMAppServiceStatusEnabled: return 1;
        case SMAppServiceStatusNotRegistered: return 0;
        case SMAppServiceStatusRequiresApproval: return 2;
        default: return -1;
    }
}

// Todos os objetos de acessibilidade pertencem à fila principal. O Rust recebe só uma geração.
static AXUIElementRef field, window;
static AXObserverRef observer;
static pid_t owner;
static uint64_t generation;
static id deactivated;

static void forget(void) {
    if (observer) {
        CFRunLoopRemoveSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(observer), kCFRunLoopCommonModes);
        CFRelease(observer);
        observer = NULL;
    }
    if (field) { CFRelease(field); field = NULL; }
    if (window) { CFRelease(window); window = NULL; }
    owner = 0;
    generation++;
}

static void focusChanged(AXObserverRef source, AXUIElementRef element, CFStringRef name, void *context) {
    if (source == observer) generation++;
}

static AXUIElementRef copyElement(AXUIElementRef app, CFStringRef name, pid_t pid) {
    CFTypeRef value = NULL;
    pid_t actual = 0;
    if (AXUIElementCopyAttributeValue(app, name, &value) != kAXErrorSuccess || !value) return NULL;
    if (CFGetTypeID(value) != AXUIElementGetTypeID() ||
        AXUIElementGetPid((AXUIElementRef)value, &actual) != kAXErrorSuccess || actual != pid) {
        CFRelease(value);
        return NULL;
    }
    return (AXUIElementRef)value;
}

static bool writable(AXUIElementRef item, bool *lines) {
    CFTypeRef role = NULL, subrole = NULL;
    Boolean editable = false;
    if (AXUIElementCopyAttributeValue(item, kAXRoleAttribute, &role) != kAXErrorSuccess || !role) return false;
    *lines = CFEqual(role, kAXTextAreaRole);
    bool allowed = *lines || CFEqual(role, kAXTextFieldRole);
    CFRelease(role);
    AXError status = AXUIElementCopyAttributeValue(item, kAXSubroleAttribute, &subrole);
    if (subrole) {
        allowed = allowed && !CFEqual(subrole, kAXSecureTextFieldSubrole);
        CFRelease(subrole);
    }
    return allowed && (status == kAXErrorSuccess || status == kAXErrorNoValue || status == kAXErrorAttributeUnsupported)
        && AXUIElementIsAttributeSettable(item, kAXSelectedTextAttribute, &editable) == kAXErrorSuccess && editable;
}

static pid_t front(void) {
    return NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;
}

static uint64_t focus(bool *lines) {
    pid_t pid = front();
    if (!deactivated || pid <= 0 || pid == getpid() || !AXIsProcessTrusted() || IsSecureEventInputEnabled()) {
        forget();
        return 0;
    }
    AXUIElementRef app = AXUIElementCreateApplication(pid);
    if (!app) { forget(); return 0; }
    AXUIElementSetMessagingTimeout(app, 0.12);
    AXUIElementRef next = copyElement(app, kAXFocusedUIElementAttribute, pid);
    AXUIElementRef nextWindow = copyElement(app, kAXFocusedWindowAttribute, pid);
    if (next) AXUIElementSetMessagingTimeout(next, 0.12);
    bool valid = next && nextWindow && writable(next, lines) && pid == front();
    if (valid && (!observer || owner != pid || !CFEqual(field, next) || !CFEqual(window, nextWindow))) {
        forget();
        valid = AXObserverCreate(pid, focusChanged, &observer) == kAXErrorSuccess
            && AXObserverAddNotification(observer, app, kAXFocusedUIElementChangedNotification, NULL) == kAXErrorSuccess
            && AXObserverAddNotification(observer, app, kAXFocusedWindowChangedNotification, NULL) == kAXErrorSuccess;
        if (valid) {
            field = (AXUIElementRef)CFRetain(next);
            window = (AXUIElementRef)CFRetain(nextWindow);
            owner = pid;
            CFRunLoopAddSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(observer), kCFRunLoopCommonModes);
        }
    }
    if (next) CFRelease(next);
    if (nextWindow) CFRelease(nextWindow);
    CFRelease(app);
    if (!valid) { forget(); return 0; }
    return generation;
}

static void onMain(dispatch_block_t work) {
    if (NSThread.isMainThread) work();
    else dispatch_sync(dispatch_get_main_queue(), work);
}

int32_t rw_front_program(char *name, size_t size) {
    __block pid_t pid = 0;
    onMain(^{
        NSRunningApplication *app = NSWorkspace.sharedWorkspace.frontmostApplication;
        if ([app.bundleIdentifier getCString:name maxLength:size encoding:NSUTF8StringEncoding])
            pid = app.processIdentifier;
        else name[0] = 0;
    });
    return pid;
}

void rw_front_title(int32_t pid, char *title, size_t size) {
    onMain(^{
        CFTypeRef value = NULL;
        AXUIElementRef app = AXUIElementCreateApplication(pid);
        if (app) AXUIElementSetMessagingTimeout(app, 0.12);
        AXUIElementRef front = app ? copyElement(app, kAXFocusedWindowAttribute, pid) : NULL;
        if (front) {
            AXUIElementSetMessagingTimeout(front, 0.12);
            AXUIElementCopyAttributeValue(front, kAXTitleAttribute, &value);
        }
        if (!value || CFGetTypeID(value) != CFStringGetTypeID() ||
            !CFStringGetCString(value, title, (CFIndex)size, kCFStringEncodingUTF8)) title[0] = 0;
        if (value) CFRelease(value);
        if (front) CFRelease(front);
        if (app) CFRelease(app);
    });
}

uint64_t rw_input_focus(bool *lines) {
    __block uint64_t result;
    onMain(^{ result = focus(lines); });
    return result;
}

// O controlador consulta o foco a cada quadro. Só a captura e a entrega precisam de IPC com o editor.
bool rw_input_current(uint64_t token) {
    __block bool current;
    onMain(^{ current = observer && token == generation && owner == front(); });
    return current;
}

static bool canWrite(uint64_t token) {
    bool lines;
    CGEventFlags modifiers = kCGEventFlagMaskCommand | kCGEventFlagMaskAlternate |
        kCGEventFlagMaskShift | kCGEventFlagMaskControl | kCGEventFlagMaskSecondaryFn;
    return token && token == generation && token == focus(&lines)
        && !(CGEventSourceFlagsState(kCGEventSourceStateCombinedSessionState) & modifiers);
}

static CFIndex caret(void) {
    CFTypeRef value = NULL;
    CFRange range = {-1, 0};
    if (AXUIElementCopyAttributeValue(field, kAXSelectedTextRangeAttribute, &value) == kAXErrorSuccess && value) {
        if (CFGetTypeID(value) == AXValueGetTypeID() && AXValueGetType((AXValueRef)value) == kAXValueCFRangeType)
            AXValueGetValue((AXValueRef)value, kAXValueCFRangeType, &range);
        CFRelease(value);
    }
    return range.location;
}

bool rw_input_write(uint64_t token, const char *text) {
    __block bool sent = false;
    onMain(^{
        NSString *replacement = [NSString stringWithUTF8String:text];
        // A seleção recebe o texto diretamente, sem trocar a área de transferência ou simular Tab e Enter.
        if (replacement.length && canWrite(token)) {
            // Há editores que retornam sucesso sem inserir. Confira o cursor sem ler o texto do usuário.
            CFIndex start = caret();
            if (start >= 0 && token == generation &&
                AXUIElementSetAttributeValue(field, kAXSelectedTextAttribute,
                    (__bridge CFStringRef)replacement) == kAXErrorSuccess && token == generation)
                sent = caret() - start == (CFIndex)replacement.length;
        }
    });
    return sent;
}

bool rw_input_enter(uint64_t token) {
    __block bool sent = false;
    onMain(^{
        CGEventRef down = CGEventCreateKeyboardEvent(NULL, kVK_Return, true);
        CGEventRef up = CGEventCreateKeyboardEvent(NULL, kVK_Return, false);
        if (down && up && CGPreflightPostEventAccess() && canWrite(token)) {
            CGEventSetFlags(down, 0);
            CGEventSetFlags(up, 0);
            CGEventPostToPid(owner, down);
            CGEventPostToPid(owner, up);
            sent = true;
        }
        if (down) CFRelease(down);
        if (up) CFRelease(up);
    });
    return sent;
}

static id localFlags, globalFlags;
static NSTimer *releaseTimer;
static bool globeInterrupted;
static EventHandlerRef handler;
static EventHotKeyRef hotkey;
static uint32_t registered;
static void (*notifyKey)(uint32_t, bool);
static const uint32_t globe = 0xa3u << 16;
static const uint32_t signature = 0x5257484b;

static OSStatus onShortcut(EventHandlerCallRef next, EventRef event, void *context) {
    EventHotKeyID key;
    if (!notifyKey || GetEventParameter(event, kEventParamDirectObject, typeEventHotKeyID,
        NULL, sizeof(key), NULL, &key) != noErr || key.signature != signature || key.id != registered)
        return eventNotHandledErr;
    notifyKey(key.id, GetEventKind(event) == kEventHotKeyPressed);
    return noErr;
}

static void interruptGlobe(void) {
    if (!releaseTimer || globeInterrupted) return;
    globeInterrupted = true;
    notifyKey(0, false);
}

static void releaseGlobe(void) {
    [releaseTimer invalidate];
    releaseTimer = nil;
    notifyKey(globe, false);
}

static void onGlobeEvent(NSEvent *event) {
    if (!notifyKey) return;
    // Só precisamos saber que outra tecla foi pressionada. Não consultar o código nem o texto dela.
    if (event.type == NSEventTypeKeyDown) {
        interruptGlobe();
        return;
    }
    bool chord = (event.modifierFlags & (NSEventModifierFlagControl | NSEventModifierFlagCommand |
        NSEventModifierFlagOption | NSEventModifierFlagShift)) != 0;
    if (chord) interruptGlobe();
    // As setas também podem trazer o sinal Fn. Apenas a tecla física inicia o ditado.
    if (event.keyCode != kVK_Function) return;
    bool down = (event.modifierFlags & NSEventModifierFlagFunction) != 0;
    if (down == (releaseTimer != nil)) return;
    bool blocked = !AXIsProcessTrusted() || IsSecureEventInputEnabled();
    if (!down) {
        if (blocked) interruptGlobe();
        releaseGlobe();
        return;
    }
    if (chord || blocked) return;
    globeInterrupted = false;
    // Uma soltura perdida cancela em vez de confirmar. Dê tempo para o evento assíncrono chegar.
    __block bool missed = false;
    releaseTimer = [NSTimer timerWithTimeInterval:0.12 repeats:YES block:^(NSTimer *timer) {
        bool up = !(CGEventSourceFlagsState(kCGEventSourceStateCombinedSessionState) & kCGEventFlagMaskSecondaryFn);
        if ((up && missed) || !AXIsProcessTrusted() || IsSecureEventInputEnabled()) {
            interruptGlobe();
            releaseGlobe();
        }
        missed = up;
    }];
    [NSRunLoop.mainRunLoop addTimer:releaseTimer forMode:NSRunLoopCommonModes];
    notifyKey(globe, true);
}

bool rw_keys_open(void (*callback)(uint32_t, bool)) {
    if (!NSThread.isMainThread || notifyKey) return false;
    if (!rw_input_at_login() && !AXIsProcessTrusted())
        AXIsProcessTrustedWithOptions((__bridge CFDictionaryRef)@{(__bridge NSString *)kAXTrustedCheckOptionPrompt: @YES});
    notifyKey = callback;
    deactivated = [NSWorkspace.sharedWorkspace.notificationCenter
        addObserverForName:NSWorkspaceDidDeactivateApplicationNotification object:nil
        queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) { forget(); }];
    NSEventMask mask = NSEventMaskFlagsChanged | NSEventMaskKeyDown;
    globalFlags = [NSEvent addGlobalMonitorForEventsMatchingMask:mask
        handler:^(NSEvent *event) { onGlobeEvent(event); }];
    localFlags = [NSEvent addLocalMonitorForEventsMatchingMask:mask
        handler:^NSEvent *(NSEvent *event) { onGlobeEvent(event); return event; }];
    EventTypeSpec events[] = {{kEventClassKeyboard, kEventHotKeyPressed}, {kEventClassKeyboard, kEventHotKeyReleased}};
    InstallApplicationEventHandler(onShortcut, 2, events, NULL, &handler);
    return true;
}

bool rw_keys_registered(uint32_t code) {
    if (code == globe) return globalFlags && localFlags && AXIsProcessTrusted();
    return hotkey && registered == code;
}

bool rw_keys_bind(uint32_t code, uint16_t physical) {
    if (code == registered) return rw_keys_registered(code);
    EventHotKeyRef replacement = NULL;
    if (code == globe) {
        if (!rw_keys_registered(code)) return false;
    } else {
        UInt32 flags = ((code & 1) ? optionKey : 0) | ((code & 2) ? controlKey : 0) | ((code & 4) ? shiftKey : 0);
        EventHotKeyID key = {signature, code};
        if (!handler || RegisterEventHotKey(physical, flags, key, GetApplicationEventTarget(),
                    0, &replacement) != noErr) return false;
    }
    if (hotkey && UnregisterEventHotKey(hotkey) != noErr) {
        if (replacement) UnregisterEventHotKey(replacement);
        return false;
    }
    hotkey = replacement;
    registered = code;
    return true;
}

void rw_keys_close(void) {
    notifyKey = NULL;
    [releaseTimer invalidate];
    releaseTimer = nil;
    if (localFlags) [NSEvent removeMonitor:localFlags];
    if (globalFlags) [NSEvent removeMonitor:globalFlags];
    if (deactivated) [NSWorkspace.sharedWorkspace.notificationCenter removeObserver:deactivated];
    localFlags = globalFlags = deactivated = nil;
    if (hotkey) UnregisterEventHotKey(hotkey);
    if (handler) RemoveEventHandler(handler);
    hotkey = NULL;
    handler = NULL;
    registered = 0;
    forget();
}
