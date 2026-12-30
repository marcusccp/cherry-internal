#define _GNU_SOURCE
#include <dlfcn.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static char *read_script(const char *path) {
    FILE *file = fopen(path, "rb");
    if (!file) return NULL;

    char *source = NULL;
    if (fseek(file, 0, SEEK_END) == 0) {
        long length = ftell(file);
        if (length > 0 && fseek(file, 0, SEEK_SET) == 0) {
            source = malloc((size_t)length + 1);
            if (source) {
                if (fread(source, 1, (size_t)length, file) != (size_t)length ||
                    memchr(source, '\0', (size_t)length)) {
                    free(source);
                    source = NULL;
                } else {
                    source[length] = '\0';
                }
            }
        }
    }
    fclose(file);
    return source;
}

static char *cached_source;
static pthread_once_t load_once = PTHREAD_ONCE_INIT;

static void load_source(void) {
    const char *path = getenv("CHERRY_SCRIPT_PATH");
    if (!path || !*path) return;
    cached_source = read_script(path);
    unlink(path);
    unsetenv("CHERRY_SCRIPT_PATH");
}

static void attach_script(void *manager) {
    pthread_once(&load_once, load_source);
    if (!manager || !cached_source) return;

    const char *key = "com.marcusccp.cherry.script";
    void *(*get_data)(void *, const char *) = dlsym(RTLD_NEXT, "g_object_get_data");
    void (*set_data)(void *, const char *, void *) = dlsym(RTLD_NEXT, "g_object_set_data");
    if (!get_data || !set_data || get_data(manager, key)) return;

    void *(*new_script)(const char *, int, int, const char *const *, const char *const *) =
        dlsym(RTLD_NEXT, "webkit_user_script_new");
    void (*unref)(void *) = dlsym(RTLD_NEXT, "webkit_user_script_unref");
    void (*add_script)(void *, void *) = dlsym(RTLD_NEXT, "webkit_user_content_manager_add_script");
    if (!new_script || !unref || !add_script) return;

    // WebKitUserContentInjectedFrames TOP_FRAME and WebKitUserScriptInjectionTime END.
    void *script = new_script(cached_source, 1, 1, NULL, NULL);
    if (script) {
        add_script(manager, script);
        set_data(manager, key, manager);
        unref(script);
    }
}

void *webkit_web_view_new_with_user_content_manager(void *manager) {
    void *(*create)(void *) = dlsym(RTLD_NEXT, "webkit_web_view_new_with_user_content_manager");
    if (!create) return NULL;
    attach_script(manager);
    return create(manager);
}

void *webkit_web_view_new(void) {
    void *(*create)(void) = dlsym(RTLD_NEXT, "webkit_web_view_new");
    void *(*get_manager)(void *) = dlsym(RTLD_NEXT, "webkit_web_view_get_user_content_manager");
    if (create && get_manager) {
        void *view = create();
        if (view) attach_script(get_manager(view));
        return view;
    }

    void *(*new_manager)(void) = dlsym(RTLD_NEXT, "webkit_user_content_manager_new");
    void (*unref)(void *) = dlsym(RTLD_NEXT, "g_object_unref");
    void *(*with_manager)(void *) = dlsym(RTLD_NEXT, "webkit_web_view_new_with_user_content_manager");
    if (new_manager && unref && with_manager) {
        void *manager = new_manager();
        if (manager) {
            attach_script(manager);
            void *view = with_manager(manager);
            unref(manager);
            return view;
        }
    }
    return create ? create() : NULL;
}
