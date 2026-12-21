#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <string.h>

static __weak NSWindow *mainPanel;
static atomic_bool panelKey;

bool rw_panel_prepare(void *rawView) {
    if (!NSThread.isMainThread) return false;
    NSView *view = (__bridge NSView *)rawView;
    NSWindow *window = view.window;
    if (!window) return false;
    mainPanel = window;
    window.opaque = NO;
    window.backgroundColor = NSColor.clearColor;
    window.hasShadow = YES;
    view.wantsLayer = YES;
    view.layer.cornerRadius = 12;
    view.layer.masksToBounds = YES;

    // O atalho pode consultar o foco em outra thread, sem bloquear a fila do AppKit.
    atomic_store(&panelKey, window.isKeyWindow);
    NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
    [center addObserverForName:NSWindowDidBecomeKeyNotification object:window queue:nil
                    usingBlock:^(NSNotification *note) { atomic_store(&panelKey, true); }];
    [center addObserverForName:NSWindowDidResignKeyNotification object:window queue:nil
                    usingBlock:^(NSNotification *note) { atomic_store(&panelKey, false); }];
    return true;
}

bool rw_panel_motion(void) { return !NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion; }
bool rw_panel_is_key(void) { return atomic_load(&panelKey); }
bool rw_panel_hidden(void) { return mainPanel && !mainPanel.isVisible; }

void rw_panel_show(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        [NSApp unhide:nil];
        [NSApp activate];
        if (mainPanel.isMiniaturized) [mainPanel deminiaturize:nil];
        [mainPanel makeKeyAndOrderFront:nil];
    });
}

intptr_t rw_choose(int kind, const char *folder, const char *name, uint8_t *out, size_t cap) {
    if (!NSThread.isMainThread) return -1;
    NSSavePanel *panel;
    if (kind == 2) {
        panel = NSSavePanel.savePanel;
        panel.message = @"Salvar backup em um novo arquivo";
        panel.directoryURL = [NSURL fileURLWithPath:[NSString stringWithUTF8String:folder] isDirectory:YES];
        panel.nameFieldStringValue = [NSString stringWithUTF8String:name];
    } else {
        NSOpenPanel *open = NSOpenPanel.openPanel;
        open.resolvesAliases = NO;
        switch (kind) {
        case 0: open.message = @"Escolha uma cópia de transcriptions.db"; break;
        case 3: open.message = @"Escolha um arquivo de áudio ou vídeo"; break;
        default: open.message = @"Abrir backup do RustWhisper"; break;
        }
        panel = open;
    }
    NSMutableArray<UTType *> *types = [NSMutableArray array];
    NSArray *extensions = @[@"rwb"];
    if (kind == 0) extensions = @[@"db", @"sqlite", @"sqlite3"];
    if (kind == 3) extensions = @[@"wav", @"mp3", @"m4a", @"ogg", @"opus", @"mp4", @"mov", @"webm"];
    for (NSString *extension in extensions) {
        UTType *type = [UTType typeWithFilenameExtension:extension];
        if (type) [types addObject:type];
    }
    panel.allowedContentTypes = types;
    if ([panel runModal] != NSModalResponseOK) return 0;
    NSURL *file = panel.URL;
    const char *path = file.isFileURL ? file.fileSystemRepresentation : NULL;
    if (!path || !*path || strlen(path) > cap) return -1;
    size_t length = strlen(path);
    memcpy(out, path, length);
    return (intptr_t)length;
}

typedef struct { double left, bottom, width, height, scale; } RWScreen;
typedef bool (*RWRenderCallback)(RWScreen, int, double, double);
enum { RWDraw, RWMove, RWLeave, RWDown, RWUp, RWOpen, RWMeeting, RWQuit, RWScroll };

@interface RWPanel : NSPanel
@end

@implementation RWPanel
- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
@end

@interface RWCanvas : NSImageView
@property(nonatomic) RWRenderCallback render;
@property(nonatomic, strong) NSStatusItem *status;
@property(nonatomic, weak) NSMenuItem *quitItem;
@property(nonatomic) BOOL pending;
- (void)step:(int)kind event:(NSEvent *)event;
@end

static RWPanel *floating;
static RWCanvas *canvas;

@implementation RWCanvas
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (BOOL)mouseDownCanMoveWindow { return NO; }
- (void)mouseEntered:(NSEvent *)event { [self step:RWMove event:event]; }
- (void)mouseMoved:(NSEvent *)event { [self step:RWMove event:event]; }
- (void)mouseExited:(NSEvent *)event { [self step:RWLeave event:event]; }
- (void)mouseDragged:(NSEvent *)event { [self step:RWMove event:event]; }
- (void)mouseDown:(NSEvent *)event { [self step:RWDown event:event]; }
- (void)mouseUp:(NSEvent *)event { [self step:RWUp event:event]; }
- (void)rightMouseUp:(NSEvent *)event { [self step:RWMeeting event:event]; }
- (void)scrollWheel:(NSEvent *)event {
    if (event.scrollingDeltaY != 0)
        [self step:event.scrollingDeltaY > 0 ? RWScroll : -RWScroll event:event];
}
- (void)menuAction:(NSMenuItem *)item { [self step:(int)item.tag event:nil]; }
- (void)quit:(id)sender { [self step:RWQuit event:nil]; }
- (void)openPanel:(NSNotification *)note {
    dispatch_async(dispatch_get_main_queue(), ^{ [self step:RWOpen event:nil]; });
}
- (void)screenChanged:(NSNotification *)note { [self step:RWDraw event:nil]; }

- (void)step:(int)kind event:(NSEvent *)event {
    if (self != canvas) return;
    NSScreen *screen = NSScreen.screens.firstObject;
    NSRect rect = screen.visibleFrame;
    RWScreen area = {rect.origin.x, rect.origin.y, rect.size.width, rect.size.height, screen.backingScaleFactor};
    NSPoint position = event ? [self.window convertPointToScreen:event.locationInWindow] : NSZeroPoint;
    if (self.render(area, kind, position.x, position.y) && !self.pending) {
        self.pending = YES;
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 16 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
            self.pending = NO;
            [self step:RWDraw event:nil];
        });
    }
}
@end

// A memória de tiny-skia deixa de existir ao sair da chamada em Rust.
static NSImage *image(const uint8_t *rgba, size_t w, size_t h, NSSize size) {
    NSData *data = [NSData dataWithBytes:rgba length:w * h * 4];
    CGDataProviderRef provider = CGDataProviderCreateWithCFData((__bridge CFDataRef)data);
    CGColorSpaceRef colors = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    CGImageRef pixels = CGImageCreate(w, h, 8, 32, 4 * w, colors,
        kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big, provider, NULL, false, kCGRenderingIntentDefault);
    NSImage *result = pixels ? [[NSImage alloc] initWithCGImage:pixels size:size] : nil;
    CGImageRelease(pixels);
    CGColorSpaceRelease(colors);
    CGDataProviderRelease(provider);
    return result;
}

bool rw_overlay_install(const uint8_t *icon, RWRenderCallback draw) {
    if (!NSThread.isMainThread || canvas) return false;
    RWPanel *panel = [[RWPanel alloc] initWithContentRect:NSMakeRect(0, 0, 64, 64)
        styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
        backing:NSBackingStoreBuffered defer:NO];
    if (!panel) return false;
    panel.releasedWhenClosed = NO;
    panel.hidesOnDeactivate = NO;
    panel.canHide = NO;
    panel.opaque = NO;
    panel.backgroundColor = NSColor.clearColor;
    panel.hasShadow = NO;
    panel.level = NSFloatingWindowLevel;
    panel.acceptsMouseMovedEvents = YES;
    panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces
        | NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorIgnoresCycle;

    RWCanvas *view = [[RWCanvas alloc] initWithFrame:panel.contentView.bounds];
    view.render = draw;
    view.imageScaling = NSImageScaleAxesIndependently;
    view.accessibilityLabel = @"Controle de ditado do RustWhisper";
    [view addTrackingArea:[[NSTrackingArea alloc] initWithRect:NSZeroRect
        options:NSTrackingActiveAlways | NSTrackingMouseEnteredAndExited | NSTrackingMouseMoved | NSTrackingInVisibleRect
        owner:view userInfo:nil]];
    panel.contentView = view;

    view.status = [NSStatusBar.systemStatusBar statusItemWithLength:NSSquareStatusItemLength];
    if (!view.status.button) {
        if (view.status) [NSStatusBar.systemStatusBar removeStatusItem:view.status];
        return false;
    }
    view.status.button.image = image(icon, 64, 64, NSMakeSize(18, 18));
    view.status.button.toolTip = @"RustWhisper";
    NSMenu *menu = [[NSMenu alloc] initWithTitle:@"RustWhisper"];
    for (NSString *title in @[@"Abrir RustWhisper", @"Reuniões", @"Sair do RustWhisper"]) {
        NSInteger tag = RWOpen + menu.numberOfItems;
        NSMenuItem *item = [menu addItemWithTitle:title action:@selector(menuAction:) keyEquivalent:@""];
        item.tag = tag;
        item.target = view;
    }
    view.status.menu = menu;
    NSMenuItem *appMenu = NSApp.mainMenu.itemArray.firstObject;
    for (NSMenuItem *item in appMenu.submenu.itemArray) {
        if (item.action == @selector(terminate:)) {
            view.quitItem = item;
            item.target = view;
            item.action = @selector(quit:);
            break;
        }
    }
    floating = panel;
    canvas = view;
    [NSNotificationCenter.defaultCenter addObserver:view selector:@selector(screenChanged:)
        name:NSApplicationDidChangeScreenParametersNotification object:nil];
    [NSDistributedNotificationCenter.defaultCenter addObserver:view selector:@selector(openPanel:)
        name:@"org.rustwhisper.OpenPanel" object:nil];
    return true;
}

void rw_overlay_present(double x, double y, double scale, uint32_t w, uint32_t h, const uint8_t *rgba) {
    NSRect frame = NSMakeRect(x, y, w / scale, h / scale);
    if (!NSEqualRects(floating.frame, frame)) [floating setFrame:frame display:NO];
    canvas.image = image(rgba, w, h, frame.size);
    if (!floating.isVisible) [floating orderFrontRegardless];
}

void rw_overlay_wake(void) {
    static atomic_bool queued;
    if (atomic_exchange(&queued, true)) return;
    dispatch_async(dispatch_get_main_queue(), ^{
        atomic_store(&queued, false);
        [canvas step:RWDraw event:nil];
    });
}

void rw_overlay_close(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (!canvas) return;
        [NSDistributedNotificationCenter.defaultCenter removeObserver:canvas];
        [NSNotificationCenter.defaultCenter removeObserver:canvas];
        canvas.quitItem.target = nil;
        canvas.quitItem.action = @selector(terminate:);
        [NSStatusBar.systemStatusBar removeStatusItem:canvas.status];
        [floating orderOut:nil];
        floating = nil;
        canvas = nil;
    });
}
