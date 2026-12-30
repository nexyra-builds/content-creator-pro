// CC-151. A separate signed app hosts a private XPC service. Only the service
// launches the interpreter. Each connection has independent inputs and limits.
#import <Foundation/Foundation.h>
#import <Security/Security.h>
#import <Security/SecTask.h>
#include <dispatch/dispatch.h>
#include <stdio.h>
#include <string.h>
#include <errno.h>
#include <signal.h>
#include <fcntl.h>
#include <spawn.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

#define SERVICE_ID @"com.nexyra.contentcreatorpro.scene.renderer"
@protocol SceneJob
- (void)stage:(NSString *)name source:(NSFileHandle *)source reply:(void (^)(BOOL))reply;
- (void)run:(NSData *)request out:(NSFileHandle *)out err:(NSFileHandle *)err
     result:(NSFileHandle *)result reply:(void (^)(int))reply;
@end

#if SCENE_SERVICE
@interface Renderer : NSObject <NSXPCListenerDelegate, SceneJob>
@property(copy) NSString *directory;
@property(atomic) BOOL cancelled;
@property(atomic) BOOL started;
- (int)execute:(NSDictionary *)job out:(NSFileHandle *)out err:(NSFileHandle *)err result:(NSFileHandle *)result;
@end

@implementation Renderer
- (BOOL)listener:(NSXPCListener *)listener shouldAcceptNewConnection:(NSXPCConnection *)connection {
    Renderer *job = [Renderer new];
    job.directory = [NSTemporaryDirectory() stringByAppendingPathComponent:NSUUID.UUID.UUIDString];
    if (![NSFileManager.defaultManager createDirectoryAtPath:job.directory withIntermediateDirectories:NO
                                                 attributes:@{NSFilePosixPermissions:@0700} error:NULL]) return NO;
    connection.exportedInterface = [NSXPCInterface interfaceWithProtocol:@protocol(SceneJob)];
    connection.exportedObject = job;
    connection.invalidationHandler = ^{ job.cancelled = YES; };
    connection.interruptionHandler = ^{ job.cancelled = YES; };
    [connection resume];
    return YES;
}

- (void)dealloc {
    if (_directory) [NSFileManager.defaultManager removeItemAtPath:_directory error:NULL];
}

// Keep memory bounded even when the input is a multi-gigabyte movie.
- (BOOL)transfer:(NSFileHandle *)src to:(NSFileHandle *)dst limit:(uint64_t)limit {
    struct stat info;
    if (!src || !dst || fstat(src.fileDescriptor, &info) || !S_ISREG(info.st_mode)
        || info.st_nlink != 1 || (uint64_t)info.st_size > limit) return NO;
    off_t left = info.st_size;
    while (left > 0 && !self.cancelled) {
        @autoreleasepool {
            NSData *block = [src readDataUpToLength:MIN(left, 262144) error:NULL];
            if (!block.length || ![dst writeData:block error:NULL]) return NO;
            left -= block.length;
        }
    }
    return !self.cancelled && !left;
}

- (void)stage:(NSString *)name source:(NSFileHandle *)source reply:(void (^)(BOOL))reply {
    if (self.started || self.cancelled || ![name.pathComponents.firstObject isEqual:@"input"]
        || [name.pathComponents containsObject:@".."] || [name.pathComponents containsObject:@"."]) {
        reply(NO); return;
    }
    NSString *path = [self.directory stringByAppendingPathComponent:name];
    if (![NSFileManager.defaultManager createDirectoryAtPath:path.stringByDeletingLastPathComponent
                                withIntermediateDirectories:YES attributes:nil error:NULL]) { reply(NO); return; }
    int fd = open(path.fileSystemRepresentation, O_CREAT|O_WRONLY|O_EXCL|O_NOFOLLOW, 0400);
    if (fd < 0) { reply(NO); return; }
    NSFileHandle *target = [[NSFileHandle alloc] initWithFileDescriptor:fd closeOnDealloc:YES];
    BOOL copied = [self transfer:source to:target limit:UINT64_MAX];
    [target closeFile];
    reply(copied);
}

- (void)run:(NSData *)request out:(NSFileHandle *)out err:(NSFileHandle *)err
     result:(NSFileHandle *)result reply:(void (^)(int))reply {
    if (self.started || self.cancelled) { reply(125); return; }
    self.started = YES;
    // The connection queue must remain free to process cancellation.
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
        @autoreleasepool {
            NSDictionary *job = [NSJSONSerialization JSONObjectWithData:request options:0 error:NULL];
            int code = [self execute:job out:out err:err result:result];
            [NSFileManager.defaultManager removeItemAtPath:self.directory error:NULL];
            reply(code);
        }
    });
}

- (int)execute:(NSDictionary *)job out:(NSFileHandle *)out err:(NSFileHandle *)err result:(NSFileHandle *)result {
    NSString *contents = NSBundle.mainBundle.bundlePath;
    // Contents/Helpers/SceneHost.app/Contents/XPCServices/<service>.xpc
    for (int i = 0; i < 5; i++) contents = contents.stringByDeletingLastPathComponent;
    NSString *bin = [contents stringByAppendingPathComponent:@"MacOS"];
    NSString *program = job[@"program"];
    if (![@[@"MacOS/ffmpeg", @"MacOS/ffprobe",
            @"Resources/runtimes/macos-aarch64/manimgl-1.7.2/bin/python3.13",
            @"Resources/runtimes/macos-aarch64/manim-0.22.1/bin/python3.13"] containsObject:program]) return 125;
    NSString *work = [self.directory stringByAppendingPathComponent:@"work"];
    NSString *input = [self.directory stringByAppendingPathComponent:@"input"];
    if (![NSFileManager.defaultManager createDirectoryAtPath:work withIntermediateDirectories:NO
                                                 attributes:nil error:NULL]) return 125;
    NSString *movie = job[@"movie"];
    if (![@[@"", @"scene.mov", @"verified.mov"] containsObject:movie]) return 125;
    NSString *output = [work stringByAppendingPathComponent:movie];
    uint64_t cap = [job[@"bytes"] unsignedLongLongValue];
    uint64_t scratch = [job[@"scratch"] unsignedLongLongValue];
    NSString *threads = [job[@"threads"] stringValue];
    NSDictionary *env = @{@"PATH":bin, @"HOME":work, @"TMPDIR":work, @"TEMP":work, @"TMP":work,
        @"NX_SCENE_INPUT":input, @"NX_MEDIA_TOOL":[bin stringByAppendingPathComponent:@"ffmpeg"],
        @"LANG":@"en_US.UTF-8", @"OMP_NUM_THREADS":threads, @"OPENBLAS_NUM_THREADS":threads,
        @"VECLIB_MAXIMUM_THREADS":threads};
    // No file name, script or other scene data is interpolated into the shell.
    __attribute__((objc_precise_lifetime)) NSMutableArray *args = [@[@"/bin/sh", @"-c",
        @"ulimit -c 0 && ulimit -n 256 && ulimit -d \"$1\" && ulimit -f \"$2\" && ulimit -t \"$3\" || exit 125\n"
         "shift 3\nexec \"$@\"",
        @"scene", [job[@"memory"] stringValue], [job[@"blocks"] stringValue], [job[@"seconds"] stringValue],
        [contents stringByAppendingPathComponent:program]] mutableCopy];
    for (NSString *arg in job[@"args"]) {
        if ([arg isEqual:job[@"work"]]) [args addObject:work];
        else if ([arg isEqual:job[@"input"]]) [args addObject:input];
        else if ([arg hasPrefix:[job[@"input"] stringByAppendingString:@"/"]])
            [args addObject:[input stringByAppendingString:[arg substringFromIndex:[job[@"input"] length]]]];
        else [args addObject:arg];
    }
    __attribute__((objc_precise_lifetime)) NSMutableArray *vars = [NSMutableArray array];
    for (NSString *key in env) [vars addObject:[NSString stringWithFormat:@"%@=%@", key, env[key]]];
    if (args.count > 256 || vars.count > 32 || self.cancelled) return 125;
    char *argv[257] = {0}, *envp[33] = {0};
    for (NSUInteger i=0; i<args.count; i++) argv[i] = (char *)[args[i] UTF8String];
    for (NSUInteger i=0; i<vars.count; i++) envp[i] = (char *)[vars[i] UTF8String];
    posix_spawn_file_actions_t actions;
    posix_spawnattr_t attributes;
    if (posix_spawn_file_actions_init(&actions)) return 125;
    if (posix_spawnattr_init(&attributes)) { posix_spawn_file_actions_destroy(&actions); return 125; }
    pid_t pid;
    int failed = posix_spawnattr_setflags(&attributes, POSIX_SPAWN_SETPGROUP | POSIX_SPAWN_CLOEXEC_DEFAULT)
        || posix_spawnattr_setpgroup(&attributes, 0)
        || posix_spawn_file_actions_addchdir_np(&actions, work.fileSystemRepresentation)
        || posix_spawn_file_actions_addopen(&actions, 0, "/dev/null", O_RDONLY, 0)
        || posix_spawn_file_actions_adddup2(&actions, out.fileDescriptor, 1)
        || posix_spawn_file_actions_adddup2(&actions, err.fileDescriptor, 2)
        || posix_spawn(&pid, argv[0], &actions, &attributes, argv, envp);
    posix_spawnattr_destroy(&attributes);
    posix_spawn_file_actions_destroy(&actions);
    if (failed) return 125;
    int status;
    double deadline = NSProcessInfo.processInfo.systemUptime + [job[@"seconds"] doubleValue];
    for (;;) {
        pid_t done = waitpid(pid, &status, WNOHANG);
        if (done < 0 && errno == EINTR) continue;
        struct stat log, stream, file;
        BOOL exceeded = fstat(err.fileDescriptor, &log) || fstat(out.fileDescriptor, &stream)
            || log.st_size > (16 << 20) || stream.st_size > cap;
        uint64_t total = exceeded ? 0 : (uint64_t)log.st_size + stream.st_size;
        if (movie.length) {
            if (lstat(output.fileSystemRepresentation, &file) == 0) {
                exceeded |= !S_ISREG(file.st_mode) || file.st_nlink != 1 || file.st_size > cap;
                total += file.st_size;
            } else if (errno != ENOENT) exceeded = YES;
        }
        exceeded |= total > scratch;
        if (done == pid) {
            kill(-pid, SIGKILL);
            if (exceeded) return 125;
            break;
        }
        if (done < 0 || exceeded || self.cancelled || NSProcessInfo.processInfo.systemUptime >= deadline) {
            kill(-pid, SIGKILL);
            while (waitpid(pid, &status, 0) < 0 && errno == EINTR) {}
            return 125;
        }
        usleep(25000);
    }
    if (!WIFEXITED(status) || WEXITSTATUS(status)) return WIFEXITED(status) ? WEXITSTATUS(status) : 1;
    if (!movie.length) return 0;
    int dir = open(work.fileSystemRepresentation, O_DIRECTORY|O_NOFOLLOW|O_RDONLY);
    if (dir < 0) return 125;
    int fd = openat(dir, movie.fileSystemRepresentation, O_RDONLY|O_NOFOLLOW|O_NONBLOCK);
    close(dir);
    if (fd < 0) return 125;
    NSFileHandle *source = [[NSFileHandle alloc] initWithFileDescriptor:fd closeOnDealloc:YES];
    return [self transfer:source to:result limit:cap] ? 0 : 125;
}
@end
#endif

int main(int argc, const char **argv) {
    @autoreleasepool {
#if SCENE_SERVICE
        SecTaskRef task = SecTaskCreateFromSelf(NULL);
        if (!task) return 125;
        id sandbox = CFBridgingRelease(SecTaskCopyValueForEntitlement(task,
                                      CFSTR("com.apple.security.app-sandbox"), NULL));
        CFRelease(task);
        if (![sandbox isEqual:@YES]) return 125;
        NSXPCListener *listener = NSXPCListener.serviceListener;
        __attribute__((objc_precise_lifetime)) Renderer *delegate = [Renderer new];
        listener.delegate = delegate;
        [listener resume];
        return 125;
#else
        if (argc != 2) return 125;
        NSData *request = [NSData dataWithBytes:argv[1] length:strlen(argv[1])];
        NSDictionary *job = [NSJSONSerialization JSONObjectWithData:request options:0 error:NULL];
        if (!job) return 125;
        NSXPCConnection *conn = [[NSXPCConnection alloc] initWithServiceName:SERVICE_ID];
        conn.remoteObjectInterface = [NSXPCInterface interfaceWithProtocol:@protocol(SceneJob)];
        [conn resume];
        id<SceneJob> remote = [conn synchronousRemoteObjectProxyWithErrorHandler:^(NSError *error) {
            fprintf(stderr, "Scene isolation unavailable (%ld)\n", (long)error.code);
            _exit(125);
        }];
        NSFileManager *files = NSFileManager.defaultManager;
        NSString *path = job[@"input"];
        BOOL directory = NO;
        if ([files fileExistsAtPath:path isDirectory:&directory]) {
            NSArray *names = directory ? [files subpathsOfDirectoryAtPath:path error:NULL] : @[@""];
            if (!names) return 125;
            for (NSString *name in names) {
                @autoreleasepool {
                    NSString *file = name.length ? [path stringByAppendingPathComponent:name] : path;
                    struct stat info;
                    if (lstat(file.fileSystemRepresentation, &info)) return 125;
                    if (S_ISDIR(info.st_mode)) continue;
                    if (!S_ISREG(info.st_mode)) return 125;
                    NSFileHandle *src = [NSFileHandle fileHandleForReadingAtPath:file];
                    if (!src) return 125;
                    __block BOOL ok = NO;
                    NSString *relative = name.length ? [@"input" stringByAppendingPathComponent:name] : @"input";
                    [remote stage:relative source:src
                            reply:^(BOOL copied) { ok = copied; }];
                    [src closeFile];
                    if (!ok) return 125;
                }
            }
        }
        NSString *movie = job[@"movie"];
        NSFileHandle *result = [NSFileHandle fileHandleForWritingAtPath:@"/dev/null"];
        if (movie.length) {
            if (![@[@"verified.mov", @"scene.mov"] containsObject:movie]) return 125;
            int fd = open(movie.fileSystemRepresentation, O_CREAT|O_WRONLY|O_EXCL|O_NOFOLLOW, 0600);
            if (fd < 0) return 125;
            result = [[NSFileHandle alloc] initWithFileDescriptor:fd closeOnDealloc:YES];
        }
        __block int status = 125;
        [remote run:request out:NSFileHandle.fileHandleWithStandardOutput
                err:NSFileHandle.fileHandleWithStandardError result:result reply:^(int code) { status = code; }];
        [conn invalidate];
        return status;
#endif
    }
}
