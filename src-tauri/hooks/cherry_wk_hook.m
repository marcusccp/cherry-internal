#import <Foundation/Foundation.h>
#import <WebKit/WebKit.h>
#import <objc/runtime.h>
#include <errno.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static char cherryScriptKey;
static uint8_t *g_masked_data = NULL;
static size_t g_masked_len = 0;
static uint8_t g_key[32];
static int g_has_payload = 0;

static void decode_xor(const uint8_t *enc, size_t len, uint8_t mask, char *out) {
    for (size_t i = 0; i < len; i++) {
        out[i] = (char)(enc[i] ^ mask);
    }
    out[len] = '\0';
}

static int hex_val(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

static int parse_hex_key(const char *hex, uint8_t out[32]) {
    if (!hex || strlen(hex) != 64) return 0;
    for (size_t i = 0; i < 32; i++) {
        int hi = hex_val(hex[i * 2]);
        int lo = hex_val(hex[i * 2 + 1]);
        if (hi < 0 || lo < 0) return 0;
        out[i] = (uint8_t)((hi << 4) | lo);
    }
    return 1;
}

static uint8_t *read_all_fd(int fd, size_t *out_len) {
    size_t cap = 65536;
    size_t len = 0;
    uint8_t *buf = malloc(cap);
    if (!buf) return NULL;

    for (;;) {
        if (len == cap) {
            size_t next = cap * 2;
            uint8_t *grown = realloc(buf, next);
            if (!grown) {
                memset_s(buf, cap, 0, cap);
                free(buf);
                return NULL;
            }
            buf = grown;
            cap = next;
        }
        ssize_t n = read(fd, buf + len, cap - len);
        if (n > 0) {
            len += (size_t)n;
        } else if (n == 0) {
            break;
        } else if (errno != EINTR) {
            memset_s(buf, cap, 0, cap);
            free(buf);
            return NULL;
        }
    }
    if (len == 0) {
        free(buf);
        return NULL;
    }
    *out_len = len;
    return buf;
}

static void load_from_fd(void) {
    // "_WK_CFG_FD" and "_WK_CFG_TK" XOR 0x4B
    static const uint8_t enc_fd[] = {0x14, 0x1c, 0x00, 0x14, 0x08, 0x0d, 0x0c, 0x14, 0x0d, 0x0f};
    static const uint8_t enc_tk[] = {0x14, 0x1c, 0x00, 0x14, 0x08, 0x0d, 0x0c, 0x14, 0x1f, 0x00};
    char var_fd[16];
    char var_tk[16];
    decode_xor(enc_fd, sizeof(enc_fd), 0x4B, var_fd);
    decode_xor(enc_tk, sizeof(enc_tk), 0x4B, var_tk);

    const char *fd_str = getenv(var_fd);
    const char *tk_str = getenv(var_tk);
    if (!fd_str || !tk_str || !*fd_str) {
        memset_s(var_fd, sizeof(var_fd), 0, sizeof(var_fd));
        memset_s(var_tk, sizeof(var_tk), 0, sizeof(var_tk));
        return;
    }
    char *end = NULL;
    long fd_val = strtol(fd_str, &end, 10);
    int key_ok = parse_hex_key(tk_str, g_key);

    unsetenv(var_fd);
    unsetenv(var_tk);
    memset_s(var_fd, sizeof(var_fd), 0, sizeof(var_fd));
    memset_s(var_tk, sizeof(var_tk), 0, sizeof(var_tk));

    if (!end || *end != '\0' || fd_val < 0 || fd_val > 65535 || !key_ok) {
        memset_s(g_key, sizeof(g_key), 0, sizeof(g_key));
        if (fd_val >= 0 && fd_val <= 65535) {
            ftruncate((int)fd_val, 0);
            close((int)fd_val);
        }
        return;
    }

    int fd = (int)fd_val;
    size_t len = 0;
    uint8_t *buf = read_all_fd(fd, &len);
    ftruncate(fd, 0);
    close(fd);
    if (!buf) {
        memset_s(g_key, sizeof(g_key), 0, sizeof(g_key));
        return;
    }
    g_masked_data = buf;
    g_masked_len = len;
    g_has_payload = 1;
}

static NSString *unmask_source(void) {
    if (!g_has_payload || !g_masked_data || g_masked_len == 0) return nil;
    uint8_t *plain = malloc(g_masked_len + 1);
    if (!plain) return nil;
    for (size_t i = 0; i < g_masked_len; i++) {
        plain[i] = g_masked_data[i] ^ g_key[i & 31] ^ (uint8_t)((i & 0xFF) * 31u);
    }
    plain[g_masked_len] = '\0';
    NSString *source = [[NSString alloc] initWithBytes:plain
                                                length:g_masked_len
                                              encoding:NSUTF8StringEncoding];
    memset_s(plain, g_masked_len + 1, 0, g_masked_len + 1);
    free(plain);
    return source;
}

static void cherryAddScript(WKWebViewConfiguration *configuration) {
    if (!configuration || !g_has_payload) return;

    WKUserContentController *controller = configuration.userContentController;
    if (objc_getAssociatedObject(controller, &cherryScriptKey)) return;

    NSString *source = unmask_source();
    if (!source.length) {
#if !__has_feature(objc_arc)
        [source release];
#endif
        return;
    }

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
    [source release];
#endif
}

@implementation WKWebView (Cherry)
- (instancetype)initCherryWithFrame:(CGRect)frame configuration:(WKWebViewConfiguration *)configuration {
    cherryAddScript(configuration);
    return [self initCherryWithFrame:frame configuration:configuration];
}
@end

__attribute__((constructor))
static void cherryInstall(void) {
    load_from_fd();
    @autoreleasepool {
        Method original = class_getInstanceMethod([WKWebView class], @selector(initWithFrame:configuration:));
        Method hook = class_getInstanceMethod([WKWebView class], @selector(initCherryWithFrame:configuration:));
        if (original && hook) method_exchangeImplementations(original, hook);
    }
}
