// ABI adapter compiled against the local SDP. No QNX structures cross into Rust.
#include <sys/utsname.h>
#include <sys/syspage.h>
#include <sys/procfs.h>
#include <sys/statvfs.h>
#include <sys/socket.h>
#include <arpa/inet.h>
#include <ifaddrs.h>
#include <unistd.h>
#include <pwd.h>
#include <time.h>
#include <stdint.h>
#include <string.h>
#include <stdio.h>
#include <devctl.h>
#include <cpuid.h>

int64_t qf_threads(int fd) {
    procfs_info info = {0};
    if (devctl(fd, DCMD_PROC_INFO, &info, sizeof info, NULL) != 0) return -1;
    return info.num_threads;
}

// Calls are synchronous. Strings remain valid only for the duration of emit.
typedef void (*emit_fn)(void *, const char *, const char *);
void qf_identity(void *ctx, emit_fn emit, int cpu_only, int privacy) {
    unsigned a,b,c,d;
    if (__get_cpuid(1,&a,&b,&c,&d) && (c & (1u << 31))) {
        __cpuid(0x40000000,a,b,c,d);
        char id[13] = {0};
        memcpy(id,&b,4); memcpy(id+4,&c,4); memcpy(id+8,&d,4);
        if (a >= 0x40000000 && a < 0x40010000 && id[0])
            emit(ctx,"Hypervisor ID",id);
    }
    char buf[1024] = {0};
    if (!cpu_only) {
        struct utsname u = {0};
        if (uname(&u) == 0) {
            emit(ctx,"OS",u.sysname);
            emit(ctx,"Release",u.release);
            emit(ctx,"Kernel build",u.version);
            emit(ctx,"Platform",u.machine);
            if (!privacy) emit(ctx,"Hostname",u.nodename);
        }
        size_t n = confstr(_CS_ARCHITECTURE,buf,sizeof buf);
        if (n && n <= sizeof buf) emit(ctx,"Architecture",buf);
        if (!privacy) {
            struct passwd pw, *found = NULL;
            if (!getpwuid_r(geteuid(), &pw, buf, sizeof buf, &found) && found) {
                if (pw.pw_name) emit(ctx,"User",pw.pw_name);
                if (pw.pw_shell) emit(ctx,"Login shell",pw.pw_shell);
            }
            if (!ttyname_r(STDIN_FILENO,buf,sizeof buf)) emit(ctx,"TTY",buf);
        }
        time_t now = time(NULL);
        struct tm local;
        if (now != (time_t)-1 && localtime_r(&now,&local) &&
            strftime(buf,sizeof buf,"%Y-%m-%d %H:%M:%S %Z",&local)) emit(ctx,"Local time",buf);
    }
    if (_syspage_ptr && _syspage_ptr->num_cpu &&
        SYSPAGE_ELEMENT_SIZE(cpuinfo) >= sizeof(struct cpuinfo_entry) &&
        SYSPAGE_ENTRY_SIZE(cpuinfo) >= SYSPAGE_ELEMENT_SIZE(cpuinfo)) {
        const struct cpuinfo_entry *cpu = SYSPAGE_ARRAY_IDX(cpuinfo,0);
        size_t len = SYSPAGE_ENTRY_SIZE(strings);
        if (cpu->name < len) {
            const char *name = (const char *)SYSPAGE_ENTRY(strings) + cpu->name;
            if (memchr(name,0,len-cpu->name)) emit(ctx,"CPU",name);
        }
        if (cpu->speed) {
            snprintf(buf,sizeof buf,"%u MHz",(unsigned)cpu->speed);
            emit(ctx,"CPU 0 speed",buf);
        }
    }
}

int64_t qf_metric(int index) {
    struct timespec ts;
    switch (index) {
    case 0: return sysconf(_SC_NPROCESSORS_ONLN);
    case 1: return sysconf(_SC_PAGESIZE);
    case 2: return getppid();
    case 5: return clock_getres(CLOCK_MONOTONIC,&ts) ? -1 : ts.tv_sec * 1000000000LL + ts.tv_nsec;
    case 4: return clock_gettime(CLOCK_MONOTONIC,&ts) ? -1 : ts.tv_sec;
    default: return -1;
    }
}

int qf_disk(const char *path, uint64_t *values) {
    struct statvfs fs;
    if (statvfs(path,&fs)) return -1;
    values[0]=fs.f_frsize;
    values[1]=fs.f_blocks;
    values[2]=fs.f_bfree;
    return 0;
}

int qf_network(void *ctx, emit_fn emit) {
    struct ifaddrs *list = NULL;
    if (getifaddrs(&list)) return -1;
    for (const struct ifaddrs *it=list; it; it=it->ifa_next) {
        if (!it->ifa_name) continue;
        char buf[INET6_ADDRSTRLEN] = {0};
        if (it->ifa_addr) {
            int af=it->ifa_addr->sa_family;
            const void *addr=NULL;
            if (af==AF_INET) addr=&((const struct sockaddr_in *)it->ifa_addr)->sin_addr;
            if (af==AF_INET6) addr=&((const struct sockaddr_in6 *)it->ifa_addr)->sin6_addr;
            if (addr && !inet_ntop(af,addr,buf,sizeof buf)) buf[0]=0;
        }
        emit(ctx,it->ifa_name,buf);
    }
    if (list) freeifaddrs(list);
    return 0;
}

#include <sys/ioctl.h>
int qf_width(void) {
    struct winsize size = {0};
    return ioctl(STDOUT_FILENO, TIOCGWINSZ, &size) == 0 ? size.ws_col : 0;
}

#include <sys/states.h>
#include <sched.h>
int qf_channels(int fd) {
    int n = -1;
    return devctl(fd, DCMD_PROC_CHANNELS, NULL, 0, &n) ? -1 : n;
}

int qf_status(int fd, uint32_t first, uint32_t *out) {
    procfs_status st = {0};
    st.tid = first;
    if (devctl(fd, DCMD_PROC_TIDSTATUS, &st, sizeof st, NULL)) return -1;
    out[0] = st.tid;
    out[1] = st.state;
    out[2] = st.policy;
    out[3] = st.priority;
    return 0;
}

#include <sys/neutrino.h>
#include <sys/trace.h>
#include <errno.h>
#include <limits.h>

int qf_trace_support(void) {
    int result = TraceEvent(_NTO_TRACE_QUERYSUPPORT);
    if (result == _NTO_TRACE_SUPPINSTR) return 1;
    if (result == _NTO_TRACE_NOINSTRSUPP) return 0;
    return -1;
}

int qf_irqs(int fd) {
    int n = -1;
    return devctl(fd, DCMD_PROC_IRQS, NULL, 0, &n) ? -1 : n;
}

// Enumerate both ID ranges separately. NULL skips dead servers.
// Reject truncated scans instead of returning a misleading complete count.
int qf_connections(int pid, int limit) {
    if (pid <= 0) return -1;
    int count = 0;
    for (int side=0; side<=1; ++side) {
        int first = side ? (int)_NTO_SIDE_CHANNEL : 0;
        for (;;) {
            int id = ConnectServerInfo_r(pid, first, NULL);
            if (id == -EINVAL) break;
            if (id < first) return -1;
            if (!side && (id & _NTO_SIDE_CHANNEL)) break;
            if (++count > limit) return -2;
            if (id == INT_MAX) break;
            first = id + 1;
        }
    }
    return count;
}

int qf_syspage(int field) {
    if (!_syspage_ptr) return -1;
    switch (field) {
    case 0: return _syspage_ptr->total_size;
    case 1: return _syspage_ptr->num_cpu;
    case 2: return SYSPAGE_ELEMENT_SIZE(intrinfo) ?
        SYSPAGE_ENTRY_SIZE(intrinfo) / SYSPAGE_ELEMENT_SIZE(intrinfo) : -1;
    default: return -1;
    }
}

int qf_fstype(const char *path, char *dst, size_t size) {
    struct statvfs fs;
    if (statvfs(path,&fs)) return -1;
    size_t n = strnlen(fs.f_basetype,sizeof fs.f_basetype);
    if (!n || n >= size) return -1;
    memcpy(dst,fs.f_basetype,n);
    dst[n]=0;
    return 0;
}
