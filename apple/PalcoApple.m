// What Palco asks of the system on a Mac, an iPhone or an iPad and egui/winit does not
// give: the system's file screens, sharing and printing, a hidden browser for the chord
// sites that refuse apps, the keyboard and the pedals of an iPhone, the battery, the
// microphone. The Android counterpart is in android/java. Called from src/apple.rs;
// compiled by build.rs.

#import <Foundation/Foundation.h>
#import <WebKit/WebKit.h>
#import <AVFoundation/AVFoundation.h>
#import <TargetConditionals.h>
#import <objc/runtime.h>

#if TARGET_OS_IPHONE
#import <UIKit/UIKit.h>
#import <GameController/GameController.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <dlfcn.h>
#else
#import <AppKit/AppKit.h>
#import <IOKit/ps/IOPowerSources.h>
#import <IOKit/ps/IOPSKeys.h>
#endif

// the same as `Callbacks` in src/apple.rs
typedef struct {
    void (*picked)(int64_t token, const char *lines);
    void (*saved)(int64_t token, bool ok);
    void (*page)(int64_t token, const char *html);
    void (*opened)(const char *lines);
    void (*typed)(const char *text);
    void (*key)(int32_t hid, bool down);
    void (*wake)(void);
} PalcoCallbacks;

static PalcoCallbacks cb;

static NSString *str(const char *s) {
    return (s ? [NSString stringWithUTF8String:s] : nil) ?: @"";
}

/// Copies a file from outside into the app's temporary folder; the number in front of the
/// name keeps two files with one name apart (Rust takes it off again).
static NSString *copy_in(NSURL *url) {
    static int64_t n = 0;
    BOOL scoped = [url startAccessingSecurityScopedResource];
    NSString *dir = [NSTemporaryDirectory() stringByAppendingPathComponent:@"palco-recebidos"];
    NSFileManager *fm = NSFileManager.defaultManager;
    [fm createDirectoryAtPath:dir withIntermediateDirectories:YES attributes:nil error:nil];
    int64_t stamp = (int64_t)(NSDate.date.timeIntervalSince1970 * 1000) + n++;
    NSString *to = [dir stringByAppendingPathComponent:[NSString stringWithFormat:@"%lld-%@", stamp, url.lastPathComponent]];
    __block BOOL ok = NO;
    // a file still in iCloud, Drive or Dropbox is brought first
    [[[NSFileCoordinator alloc] initWithFilePresenter:nil] coordinateReadingItemAtURL:url options:0 error:nil byAccessor:^(NSURL *from) {
        ok = [fm copyItemAtURL:from toURL:[NSURL fileURLWithPath:to] error:nil];
    }];
    if (scoped) [url stopAccessingSecurityScopedResource];
#if TARGET_OS_IPHONE
    // the camera's own format, which Palco does not read
    if (ok && [@[ @"heic", @"heif" ] containsObject:to.pathExtension.lowercaseString]) {
        NSString *jpg = [to.stringByDeletingPathExtension stringByAppendingPathExtension:@"jpg"];
        NSData *d = UIImageJPEGRepresentation([UIImage imageWithContentsOfFile:to], 0.9);
        if ([d writeToFile:jpg atomically:YES]) {
            [fm removeItemAtPath:to error:nil];
            return jpg;
        }
    }
#endif
    return ok ? to : nil;
}

// ------------------------------------------------------------ hidden browser

/// Loads a page out of sight and hands its HTML over once a second, until the app has
/// what it needs (or 35 s pass). Only the page's own site and Cifra Club's file server may
/// load: no ads, no trackers, no pictures.
@interface PalcoWeb : NSObject
@property WKWebView *web;
@property int64_t token;
@property int tries;
@property NSTimer *timer;
@end

static NSMutableDictionary<NSNumber *, PalcoWeb *> *pages;

static NSString *const kRules =
    @"[{\"trigger\":{\"url-filter\":\".*\",\"load-type\":[\"third-party\"]},\"action\":{\"type\":\"block\"}},"
     "{\"trigger\":{\"url-filter\":\"^https?://([^/]+\\\\.)?sscdn\\\\.co/\"},\"action\":{\"type\":\"ignore-previous-rules\"}},"
     "{\"trigger\":{\"url-filter\":\".*\",\"resource-type\":[\"image\",\"media\",\"font\"]},\"action\":{\"type\":\"block\"}}]";

@implementation PalcoWeb
- (void)start:(NSString *)url {
    WKWebViewConfiguration *c = [WKWebViewConfiguration new];
#if TARGET_OS_IPHONE
    c.applicationNameForUserAgent = @"Version/18.0 Mobile/15E148 Safari/604.1";
#else
    c.applicationNameForUserAgent = @"Version/18.0 Safari/605.1.15";
#endif
    NSURL *u = [NSURL URLWithString:url];
    if (!u) return [self stop];
    [WKContentRuleListStore.defaultStore compileContentRuleListForIdentifier:@"palco" encodedContentRuleList:kRules completionHandler:^(WKContentRuleList *list, NSError *e) {
        if (list) [c.userContentController addContentRuleList:list];
        else NSLog(@"Palco: ad blocker: %@", e);
        if (!pages[@(self.token)]) return; // no longer wanted
        self.web = [[WKWebView alloc] initWithFrame:CGRectMake(0, 0, 400, 800) configuration:c];
#if TARGET_OS_IPHONE
        // in the window, so that the page really runs, but behind everything and not touchable
        UIView *host = UIApplication.sharedApplication.windows.firstObject;
        self.web.userInteractionEnabled = NO;
        self.web.alpha = 0.02;
        [host insertSubview:self.web atIndex:0];
#endif
        [self.web loadRequest:[NSURLRequest requestWithURL:u]];
        self.timer = [NSTimer scheduledTimerWithTimeInterval:1 target:self selector:@selector(look) userInfo:nil repeats:YES];
    }];
}
- (void)look {
    if (++self.tries > 35) return [self stop];
    int64_t token = self.token;
    [self.web evaluateJavaScript:@"document.readyState == 'loading' ? '' : document.documentElement.outerHTML" completionHandler:^(id r, NSError *e) {
        if ([r isKindOfClass:NSString.class]) cb.page(token, [(NSString *)r UTF8String] ?: "");
    }];
}
- (void)stop {
    [self.timer invalidate];
    self.timer = nil;
    [self.web stopLoading];
#if TARGET_OS_IPHONE
    [self.web removeFromSuperview];
#endif
    self.web = nil;
    [pages removeObjectForKey:@(self.token)];
}
@end

void palco_web_load(int64_t token, const char *url) {
    NSString *u = str(url);
    dispatch_async(dispatch_get_main_queue(), ^{
        if (!pages) pages = [NSMutableDictionary new];
        PalcoWeb *w = [PalcoWeb new];
        w.token = token;
        pages[@(token)] = w;
        [w start:u];
    });
}

void palco_web_finish(int64_t token) {
    dispatch_async(dispatch_get_main_queue(), ^{ [pages[@(token)] stop]; });
}

void palco_free(char *s) { free(s); }

#if TARGET_OS_IPHONE
// ============================================================ iPhone and iPad

static UIWindow *window(void) {
    for (UIWindow *w in UIApplication.sharedApplication.windows)
        if (w.isKeyWindow) return w;
    return UIApplication.sharedApplication.windows.firstObject;
}

static UIViewController *top(void) {
    UIViewController *c = window().rootViewController;
    while (c.presentedViewController && !c.presentedViewController.isBeingDismissed) c = c.presentedViewController;
    return c;
}

/// On an iPad these screens hang from a point of the window.
static void hang(UIViewController *c, UIViewController *from) {
    UIPopoverPresentationController *p = c.popoverPresentationController;
    p.sourceView = from.view;
    p.sourceRect = CGRectMake(CGRectGetMidX(from.view.bounds), CGRectGetMidY(from.view.bounds), 1, 1);
    p.permittedArrowDirections = 0;
}

// ---------------------------------------------------- files

typedef NS_ENUM(NSInteger, PalcoWant) { WantPick, WantSave, WantPlace };

@interface PalcoFiles : NSObject <UIDocumentPickerDelegate, UIAdaptivePresentationControllerDelegate>
@property int64_t token;
@property PalcoWant want;
@property BOOL done;
@end

@implementation PalcoFiles
- (void)answer:(NSArray<NSURL *> *)urls {
    if (self.done) return;
    self.done = YES;
    int64_t token = self.token;
    if (self.want == WantSave) {
        cb.saved(token, urls.count > 0);
    } else if (self.want == WantPlace) {
        NSURL *u = urls.firstObject;
        BOOL scoped = [u startAccessingSecurityScopedResource];
        NSData *mark = [u bookmarkDataWithOptions:0 includingResourceValuesForKeys:nil relativeToURL:nil error:nil];
        if (scoped) [u stopAccessingSecurityScopedResource];
        // its address, the folder's name, and "1": it may be written again
        NSString *s = !u ? @"" : !mark ? @"-\n-\n0" : [NSString stringWithFormat:@"%@\n%@\n1", [mark base64EncodedStringWithOptions:0], u.URLByDeletingLastPathComponent.lastPathComponent ?: @"-"];
        cb.picked(token, s.UTF8String);
    } else {
        // big files may take a while
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
            NSMutableArray *out = [NSMutableArray new];
            for (NSURL *u in urls) {
                NSString *p = copy_in(u);
                if (p) [out addObject:p];
            }
            cb.picked(token, [out componentsJoinedByString:@"\n"].UTF8String);
        });
    }
}
- (void)documentPicker:(UIDocumentPickerViewController *)p didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls { [self answer:urls]; }
- (void)documentPickerWasCancelled:(UIDocumentPickerViewController *)p { [self answer:@[]]; }
- (void)presentationControllerDidDismiss:(UIPresentationController *)p {
    // dragged down without choosing; a choice, if there was one, answers first
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC / 2), dispatch_get_main_queue(), ^{ [self answer:@[]]; });
}
@end

// The system's screens open once the frame being drawn has ended, never in the middle of it
// (winit does not expect to be called back there).
static void later(dispatch_block_t b) { dispatch_async(dispatch_get_main_queue(), b); }

static bool show_picker(UIDocumentPickerViewController *p, int64_t token, PalcoWant want) {
    PalcoFiles *f = [PalcoFiles new];
    f.token = token;
    f.want = want;
    p.delegate = f;
    objc_setAssociatedObject(p, "palco", f, OBJC_ASSOCIATION_RETAIN);
    later(^{
        UIViewController *from = top();
        if (!from) return [f answer:@[]];
        [from presentViewController:p animated:YES completion:nil];
        p.presentationController.delegate = f;
    });
    return true;
}

bool palco_pick(int64_t token, const char *mimes, bool many) {
    NSMutableArray<UTType *> *types = [NSMutableArray new];
    for (NSString *m in [str(mimes) componentsSeparatedByString:@","]) {
        if ([m hasPrefix:@"image/"]) [types addObject:UTTypeImage];
        else if ([m hasPrefix:@"audio/"]) [types addObject:UTTypeAudio];
        else if ([m isEqualToString:@"application/pdf"]) [types addObject:UTTypePDF];
        else [types addObject:UTTypeItem]; // chord files have endings iOS does not know
    }
    UIDocumentPickerViewController *p = [[UIDocumentPickerViewController alloc] initForOpeningContentTypes:types asCopy:YES];
    p.allowsMultipleSelection = many;
    return show_picker(p, token, WantPick);
}

static bool export_file(int64_t token, NSString *src, NSString *name, PalcoWant want) {
    NSFileManager *fm = NSFileManager.defaultManager;
    NSString *dir = [NSTemporaryDirectory() stringByAppendingPathComponent:[NSString stringWithFormat:@"palco-guardar/%lld", token]];
    NSString *to = [dir stringByAppendingPathComponent:name];
    [fm removeItemAtPath:dir error:nil];
    [fm createDirectoryAtPath:dir withIntermediateDirectories:YES attributes:nil error:nil];
    BOOL ok = src ? [fm copyItemAtPath:src toPath:to error:nil] : [fm createFileAtPath:to contents:[@"Palco" dataUsingEncoding:NSUTF8StringEncoding] attributes:nil];
    if (!ok) return false;
    return show_picker([[UIDocumentPickerViewController alloc] initForExportingURLs:@[ [NSURL fileURLWithPath:to] ] asCopy:YES], token, want);
}

bool palco_save(int64_t token, const char *src, const char *name) { return export_file(token, str(src), str(name), WantSave); }

/// Choose once where a file goes, and keep the right to write it again later.
bool palco_place(int64_t token, const char *name) { return export_file(token, nil, str(name), WantPlace); }

bool palco_rewrite(int64_t token, const char *src, const char *mark) {
    NSData *d = [[NSData alloc] initWithBase64EncodedString:str(mark) options:0];
    NSString *from = str(src);
    if (!d) return false;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_UTILITY, 0), ^{
        BOOL stale = NO;
        NSURL *u = [NSURL URLByResolvingBookmarkData:d options:0 relativeToURL:nil bookmarkDataIsStale:&stale error:nil];
        BOOL scoped = [u startAccessingSecurityScopedResource];
        NSData *bytes = [NSData dataWithContentsOfFile:from options:NSDataReadingMappedIfSafe error:nil];
        __block BOOL ok = NO;
        if (u && bytes)
            [[[NSFileCoordinator alloc] initWithFilePresenter:nil] coordinateWritingItemAtURL:u options:NSFileCoordinatorWritingForReplacing error:nil byAccessor:^(NSURL *to) {
                ok = [bytes writeToURL:to options:0 error:nil];
            }];
        if (scoped) [u stopAccessingSecurityScopedResource];
        cb.saved(token, ok);
    });
    return true;
}

bool palco_share_text(const char *text) {
    NSString *t = str(text);
    later(^{
        UIViewController *from = top();
        UIActivityViewController *c = [[UIActivityViewController alloc] initWithActivityItems:@[ t ] applicationActivities:nil];
        hang(c, from);
        [from presentViewController:c animated:YES completion:nil];
    });
    return true;
}

bool palco_print(const char *path, const char *job) {
    NSURL *u = [NSURL fileURLWithPath:str(path)];
    if (![UIPrintInteractionController canPrintURL:u]) return false;
    UIPrintInfo *info = UIPrintInfo.printInfo;
    info.jobName = str(job);
    later(^{
        UIPrintInteractionController *p = UIPrintInteractionController.sharedPrintController;
        p.printInfo = info;
        p.printingItem = u;
        UIViewController *from = top();
        if (UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad)
            [p presentFromRect:CGRectMake(CGRectGetMidX(from.view.bounds), 60, 1, 1) inView:from.view animated:YES completionHandler:nil];
        else
            [p presentAnimated:YES completionHandler:nil];
    });
    return true;
}

/// The system's screen that connects Bluetooth MIDI pedals and keyboards. Not in the simulator.
bool palco_midi_bluetooth(void) {
    dlopen("/System/Library/Frameworks/CoreAudioKit.framework/CoreAudioKit", RTLD_NOW);
    Class k = NSClassFromString(@"CABTMIDICentralViewController");
    UIViewController *from = top();
    if (!k || !from) return false;
    UIViewController *c = [k new];
    UINavigationController *n = [[UINavigationController alloc] initWithRootViewController:c];
    c.navigationItem.rightBarButtonItem = [[UIBarButtonItem alloc] initWithBarButtonSystemItem:UIBarButtonSystemItemDone primaryAction:[UIAction actionWithHandler:^(UIAction *a) { [n dismissViewControllerAnimated:YES completion:nil]; }]];
    later(^{ [from presentViewController:n animated:YES completion:nil]; });
    return true;
}

// ---------------------------------------------------- clipboard

void palco_copy(const char *text) { UIPasteboard.generalPasteboard.string = str(text); }
bool palco_has_text(void) { return UIPasteboard.generalPasteboard.hasStrings; }
char *palco_paste(void) {
    NSString *s = UIPasteboard.generalPasteboard.string;
    return s ? strdup(s.UTF8String) : NULL;
}

// ---------------------------------------------------- device

void palco_keep_awake(bool on) { UIApplication.sharedApplication.idleTimerDisabled = on; }

int32_t palco_battery(void) {
    UIDevice *d = UIDevice.currentDevice;
    d.batteryMonitoringEnabled = YES;
    return d.batteryLevel < 0 ? -1 : (int32_t)lroundf(d.batteryLevel * 100);
}

/// The metronome and the tracks sound even with the side switch on silent, and over the
/// music of other apps; with the microphone, sound keeps coming out of the loudspeaker.
static void sound(BOOL mic) {
    AVAudioSession *s = AVAudioSession.sharedInstance;
    NSError *e = nil;
    AVAudioSessionCategoryOptions o = AVAudioSessionCategoryOptionMixWithOthers;
    if (mic) o |= AVAudioSessionCategoryOptionDefaultToSpeaker | AVAudioSessionCategoryOptionAllowBluetoothA2DP;
    [s setCategory:mic ? AVAudioSessionCategoryPlayAndRecord : AVAudioSessionCategoryPlayback mode:AVAudioSessionModeDefault options:o error:&e];
    [s setActive:YES error:&e];
    if (e) NSLog(@"Palco: sound: %@", e);
}

bool palco_ask_mic(void) {
    AVAudioSession *s = AVAudioSession.sharedInstance;
    if (s.recordPermission == AVAudioSessionRecordPermissionGranted) {
        if (![s.category isEqualToString:AVAudioSessionCategoryPlayAndRecord]) sound(YES);
        return true;
    }
    if (s.recordPermission == AVAudioSessionRecordPermissionUndetermined)
        [s requestRecordPermission:^(BOOL ok) { cb.wake(); }];
    return false;
}

// ---------------------------------------------------- screen and keyboard

static CGRect keyboard; // in the screen; empty when there is none

/// The edges taken by the status bar, the notch, the home line and the keyboard, in pixels.
void palco_insets(float out[4]) {
    UIWindow *w = window();
    if (!w) return;
    UIEdgeInsets i = w.safeAreaInsets;
    CGFloat s = w.rootViewController.view.contentScaleFactor, bottom = i.bottom;
    if (!CGRectIsEmpty(keyboard)) {
        CGRect k = [w convertRect:keyboard fromCoordinateSpace:w.screen.coordinateSpace], b = w.bounds;
        // a small floating keyboard (iPad) is not an edge
        if (CGRectGetMaxY(k) >= CGRectGetMaxY(b) - 2 && CGRectGetWidth(k) >= CGRectGetWidth(b) - 2)
            bottom = MAX(bottom, CGRectGetMaxY(b) - CGRectGetMinY(k));
    }
    out[0] = i.left * s;
    out[1] = i.top * s;
    out[2] = i.right * s;
    out[3] = bottom * s;
}

// winit passes the on-screen keyboard's text one letter at a time and egui drops its
// Return key: what is typed comes straight here instead.
static void insert_text(id self, SEL cmd, NSString *text) { cb.typed(text.UTF8String ?: ""); }
static NSInteger no_correction(id self, SEL cmd) { return UITextAutocorrectionTypeNo; }
static NSInteger no_capitals(id self, SEL cmd) { return UITextAutocapitalizationTypeNone; }
static NSInteger dark(id self, SEL cmd) { return UIKeyboardAppearanceDark; }

/// Once the window is there.
void palco_hook_view(void) {
    static BOOL done = NO;
    UIWindow *w = window();
    Class k = [w.rootViewController.view class];
    if (done || !w || ![k instancesRespondToSelector:@selector(insertText:)]) return;
    done = YES;
    w.overrideUserInterfaceStyle = UIUserInterfaceStyleDark; // the status bar in white
    class_replaceMethod(k, @selector(insertText:), (IMP)insert_text, "v@:@");
    class_replaceMethod(k, @selector(autocorrectionType), (IMP)no_correction, "q@:");
    class_replaceMethod(k, @selector(autocapitalizationType), (IMP)no_capitals, "q@:");
    class_replaceMethod(k, @selector(keyboardAppearance), (IMP)dark, "q@:");
}

// Page-turning pedals are Bluetooth keyboards, and winit does not hear a real keyboard on
// an iPhone or iPad.
static void hear(GCKeyboard *k) {
    k.keyboardInput.keyChangedHandler = ^(GCKeyboardInput *i, GCControllerButtonInput *b, GCKeyCode code, BOOL down) { cb.key((int32_t)code, down); };
}

// ---------------------------------------------------- files opened with Palco

@interface PalcoDelegate : NSObject <UIApplicationDelegate>
@end

static NSURL *first_url; // the one the app was started with, which may come twice

static void open_url(NSURL *u) {
    NSString *p = u.isFileURL ? copy_in(u) : nil;
    if (p) cb.opened(p.UTF8String);
}

@implementation PalcoDelegate
- (BOOL)application:(UIApplication *)a openURL:(NSURL *)u options:(NSDictionary *)o {
    if (first_url && [u isEqual:first_url]) first_url = nil; else open_url(u);
    return YES;
}
@end

void palco_start(const PalcoCallbacks *c) {
    cb = *c;
    static PalcoDelegate *delegate;
    NSNotificationCenter *n = NSNotificationCenter.defaultCenter;
    [n addObserverForName:UIApplicationDidFinishLaunchingNotification object:nil queue:nil usingBlock:^(NSNotification *note) {
        sound(NO);
        UIApplication *app = UIApplication.sharedApplication;
        if (!app.delegate) app.delegate = delegate = [PalcoDelegate new];
        NSURL *u = note.userInfo[UIApplicationLaunchOptionsURLKey];
        if (u) {
            first_url = u;
            open_url(u);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 3 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{ first_url = nil; });
        }
        hear(GCKeyboard.coalescedKeyboard);
    }];
    [n addObserverForName:GCKeyboardDidConnectNotification object:nil queue:nil usingBlock:^(NSNotification *note) { hear(GCKeyboard.coalescedKeyboard); }];
    [n addObserverForName:UIKeyboardWillChangeFrameNotification object:nil queue:nil usingBlock:^(NSNotification *note) {
        keyboard = [note.userInfo[UIKeyboardFrameEndUserInfoKey] CGRectValue];
        cb.wake();
    }];
    [n addObserverForName:UIKeyboardWillHideNotification object:nil queue:nil usingBlock:^(NSNotification *note) {
        keyboard = CGRectZero;
        cb.wake();
    }];
}

#else
// ============================================================ Mac

void palco_keep_awake(bool on) {
    static id<NSObject> hold;
    NSProcessInfo *p = NSProcessInfo.processInfo;
    if (on && !hold) hold = [p beginActivityWithOptions:NSActivityIdleDisplaySleepDisabled | NSActivityUserInitiated reason:@"Palco"];
    if (!on && hold) {
        [p endActivity:hold];
        hold = nil;
    }
}

/// A MacBook's battery; -1 on a Mac without one.
int32_t palco_battery(void) {
    int32_t level = -1;
    CFTypeRef info = IOPSCopyPowerSourcesInfo();
    if (!info) return level;
    NSArray *list = CFBridgingRelease(IOPSCopyPowerSourcesList(info));
    for (id s in list) {
        NSDictionary *d = (__bridge NSDictionary *)IOPSGetPowerSourceDescription(info, (__bridge CFTypeRef)s);
        int max = [d[@kIOPSMaxCapacityKey] intValue];
        if ([d[@kIOPSTypeKey] isEqual:@kIOPSInternalBatteryType] && max > 0) level = [d[@kIOPSCurrentCapacityKey] intValue] * 100 / max;
    }
    CFRelease(info);
    return level;
}

bool palco_ask_mic(void) {
    AVAuthorizationStatus s = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
    if (s == AVAuthorizationStatusNotDetermined)
        [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL ok) { cb.wake(); }];
    return s == AVAuthorizationStatusAuthorized;
}

/// Files double-clicked in the Finder come as an event, not on the command line.
@interface PalcoOpener : NSObject
@end

@implementation PalcoOpener
- (void)open:(NSAppleEventDescriptor *)e reply:(NSAppleEventDescriptor *)r {
    NSAppleEventDescriptor *list = [e paramDescriptorForKeyword:keyDirectObject];
    NSMutableArray *out = [NSMutableArray new];
    for (NSInteger i = 1; i <= list.numberOfItems; i++) {
        NSString *s = [[list descriptorAtIndex:i] coerceToDescriptorType:typeFileURL].data.length
            ? [[NSString alloc] initWithData:[[list descriptorAtIndex:i] coerceToDescriptorType:typeFileURL].data encoding:NSUTF8StringEncoding]
            : nil;
        NSString *p = s ? [NSURL URLWithString:s].path : nil;
        if (p) [out addObject:p];
    }
    if (out.count) cb.opened([out componentsJoinedByString:@"\n"].UTF8String);
}
@end

void palco_start(const PalcoCallbacks *c) {
    cb = *c;
    static PalcoOpener *opener;
    opener = [PalcoOpener new];
    [NSNotificationCenter.defaultCenter addObserverForName:NSApplicationWillFinishLaunchingNotification object:nil queue:nil usingBlock:^(NSNotification *n) {
        [NSAppleEventManager.sharedAppleEventManager setEventHandler:opener andSelector:@selector(open:reply:) forEventClass:kCoreEventClass andEventID:kAEOpenDocuments];
    }];
}
#endif
