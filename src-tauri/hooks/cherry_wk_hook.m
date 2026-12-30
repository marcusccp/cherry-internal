#import <Foundation/Foundation.h>
#import <WebKit/WebKit.h>
#import <objc/runtime.h>
#include <stdlib.h>
#include <unistd.h>

static char cherryScriptKey;

static NSString *cherryLoadSource(void) {
    static NSString *cachedSource;
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        const char *path = getenv("CHERRY_SCRIPT_PATH");
        if (!path || !*path) return;
        NSString *file = [NSString stringWithUTF8String:path];
        NSString *source = file ? [NSString stringWithContentsOfFile:file
                                                            encoding:NSUTF8StringEncoding
                                                               error:NULL] : nil;
        unlink(path);
        unsetenv("CHERRY_SCRIPT_PATH");
        if (source.length) cachedSource = [source copy];
    });
    return cachedSource;
}

static void cherryAddScript(WKWebViewConfiguration *configuration) {
    NSString *source = cherryLoadSource();
    if (!configuration || !source) return;

    WKUserContentController *controller = configuration.userContentController;
    if (objc_getAssociatedObject(controller, &cherryScriptKey)) return;

    if (!controller) {
        controller = [[WKUserContentController alloc] init];
        configuration.userContentController = controller;
#if !__has_feature(objc_arc)
        [controller release];
#endif
    }
    WKUserScript *script = [[WKUserScript alloc] initWithSource:source
                                                injectionTime:WKUserScriptInjectionTimeAtDocumentEnd
                                             forMainFrameOnly:YES];
    [controller addUserScript:script];
    objc_setAssociatedObject(controller, &cherryScriptKey, @YES, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
#if !__has_feature(objc_arc)
    [script release];
#endif
}

@implementation WKWebView (Cherry)
- (instancetype)initCherryWithFrame:(CGRect)frame configuration:(WKWebViewConfiguration *)configuration {
    cherryAddScript(configuration);
    // After the exchange this selector calls WebKit's original initializer.
    return [self initCherryWithFrame:frame configuration:configuration];
}
@end

__attribute__((constructor))
static void cherryInstall(void) {
    @autoreleasepool {
        Method original = class_getInstanceMethod([WKWebView class], @selector(initWithFrame:configuration:));
        Method hook = class_getInstanceMethod([WKWebView class], @selector(initCherryWithFrame:configuration:));
        if (original && hook) method_exchangeImplementations(original, hook);
    }
}
