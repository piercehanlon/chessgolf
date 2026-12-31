/* avx512run: runs a small static x86-64 Linux program on a processor without
 * AVX-512, by carrying out the few AVX-512 instructions that the processor
 * refuses. It knows no chess and it does not change the program's file.
 *
 *     avx512run [--trap] [--stats <file>] <program> [argument...]
 *
 * The program is loaded into this process as the kernel would load it, and
 * started with cleared registers. So its input, output, exit status, signals
 * and crashes are those of this process, and there is no second process.
 *
 * At the first refusal of an instruction (SIGILL) the instruction is decoded
 * and a small stub is made for it, which saves the registers, calls emulate()
 * and goes on behind the instruction. In memory the instruction is then
 * overwritten with a jump to that stub. With --trap nothing is overwritten, so
 * every execution is refused again; this is slow and there to compare.
 * --stats writes two 64-bit counts into the file: refusals, and emulated
 * instructions.
 *
 * Carried out, and only in this form (512 bits, no mask, no broadcast):
 *
 *     vpxord      zmm, zmm, zmm/m512          EVEX.512.66.0F.W0 EF /r
 *     vmovdqa64   zmm, zmm/m512               EVEX.512.66.0F.W1 6F /r
 *     vmovdqa64   zmm/m512, zmm               EVEX.512.66.0F.W1 7F /r
 *     vpsubb      zmm, zmm, zmm/m512          EVEX.512.66.0F.WIG F8 /r
 *     vshufi64x2  zmm, zmm, zmm/m512, imm8    EVEX.512.66.0F3A.W1 43 /r ib
 *     vptestmb    k, zmm, zmm/m512            EVEX.512.66.0F38.W0 26 /r
 *     kmovq       r64, k                      VEX.L0.F2.0F.W1 93 /r
 *
 * Any other refused instruction ends the program with a message and SIGILL.
 *
 * Limits. The low 256 bits of zmm0 to zmm15 are the processor's ymm0 to ymm15.
 * An AVX instruction that the processor runs itself would have to clear the
 * upper half of the register, and this is not seen here: the program must have
 * no vector instructions of its own that write a register which it also uses
 * with AVX-512. It must have one thread.
 */
#define _GNU_SOURCE
#include <elf.h>
#include <fcntl.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <ucontext.h>
#include <unistd.h>

enum op { VPXORD, VMOV_LOAD, VMOV_STORE, VPSUBB, VSHUFI64X2, VPTESTMB, KMOVQ };

struct insn {
    enum op op;
    int len;
    int reg;       /* ModRM.reg, extended */
    int vvvv;      /* first source */
    int rm;        /* register operand, if mem is 0 */
    int mem;
    int base;      /* -1: none; -2: the address of the next instruction */
    int index;     /* -1: none */
    int scale;
    int64_t disp;
    int imm;
};

struct site {
    uint8_t *at;
    uint8_t *stub;
    struct insn insn;
};

#define SITES 1024
#define STUB 64
#define STUBS_AT ((void *)0x40000000)
#define STUB_STACK (64 * 1024)

/* The emulated registers. The low half of zmm0 to zmm15 is copied from and to
 * the processor around every instruction. */
uint8_t zmm[32][64] __attribute__((aligned(64), used));
static uint64_t kreg[8];
void *resume __attribute__((used));

static struct site sites[SITES];
static int site_count;
static uint8_t *stubs, *cell, *stack_top;
static int trap_only;
static uint64_t unused_counts[2];
static uint64_t *counts = unused_counts;
static pid_t main_thread;

static void say(const char *text) {
    ssize_t ignored = write(2, text, strlen(text));
    (void)ignored;
}

static void die(const char *text) {
    say("avx512run: ");
    say(text);
    say("\n");
    exit(126);
}

/* Ends the process by this signal, as the program would have ended. */
static void crash(int sig) {
    signal(sig, SIG_DFL);
    sigset_t set;
    sigemptyset(&set);
    sigaddset(&set, sig);
    sigprocmask(SIG_UNBLOCK, &set, NULL);
    raise(sig);
    _exit(128 + sig);
}

/* Reads the ModRM byte and what follows it. n is the factor of an 8-bit
 * displacement: 64 for every EVEX instruction here. */
static const uint8_t *operand(const uint8_t *p, struct insn *i, int r, int x, int b, int n) {
    int modrm = *p++;
    int mod = modrm >> 6, rm = modrm & 7;
    i->reg = ((modrm >> 3) & 7) | r;
    i->base = i->index = -1;
    i->scale = 0;
    i->disp = 0;
    if (mod == 3) {
        i->mem = 0;
        i->rm = rm | (b << 3) | (x << 4);
        return p;
    }
    i->mem = 1;
    if (rm == 4) {
        int sib = *p++;
        i->scale = sib >> 6;
        int index = ((sib >> 3) & 7) | (x << 3);
        if (index != 4)
            i->index = index;
        if ((sib & 7) == 5 && mod == 0)
            mod = 4; /* no base, 32-bit displacement */
        else
            i->base = (sib & 7) | (b << 3);
    } else if (rm == 5 && mod == 0) {
        i->base = -2;
        mod = 4;
    } else {
        i->base = rm | (b << 3);
    }
    if (mod == 1) {
        i->disp = (int64_t)(int8_t)*p * n;
        p += 1;
    } else if (mod == 2 || mod == 4) {
        int32_t d;
        memcpy(&d, p, 4);
        i->disp = d;
        p += 4;
    }
    return p;
}

/* 1 if the bytes at `code` are one of the instructions above. */
static int decode(const uint8_t *code, struct insn *i) {
    const uint8_t *p = code;
    memset(i, 0, sizeof *i);
    if (p[0] == 0xC4) {
        /* kmovq r64, k: inverted X and B set, map 0F; W1, vvvv unused, L0, F2 */
        if ((p[1] & 0x7F) != 0x61 || p[2] != 0xFB || p[3] != 0x93 || (p[4] >> 6) != 3)
            return 0;
        i->op = KMOVQ;
        i->reg = ((p[4] >> 3) & 7) | ((~p[1] >> 7 & 1) << 3);
        i->rm = p[4] & 7;
        i->len = 5;
        return 1;
    }
    if (p[0] != 0x62)
        return 0;
    int p0 = p[1], p1 = p[2], p2 = p[3], opcode = p[4];
    int map = p0 & 3;
    /* reserved bits, prefix 66, no zeroing, 512 bits, no broadcast, no mask */
    if ((p0 & 0x0C) || (p1 & 0x04) == 0 || (p1 & 3) != 1 || (p2 & 0xF7) != 0x40)
        return 0;
    int r = (~p0 >> 7 & 1) << 3 | (~p0 >> 4 & 1) << 4;
    int x = ~p0 >> 6 & 1, b = ~p0 >> 5 & 1;
    int w = p1 >> 7;
    int vvvv = (~p1 >> 3 & 15) | (~p2 >> 3 & 1) << 4;
    if (map == 1 && opcode == 0xEF && !w)
        i->op = VPXORD;
    else if (map == 1 && opcode == 0x6F && w && vvvv == 0)
        i->op = VMOV_LOAD;
    else if (map == 1 && opcode == 0x7F && w && vvvv == 0)
        i->op = VMOV_STORE;
    else if (map == 1 && opcode == 0xF8)
        i->op = VPSUBB;
    else if (map == 3 && opcode == 0x43 && w)
        i->op = VSHUFI64X2;
    else if (map == 2 && opcode == 0x26 && !w && r == 0)
        i->op = VPTESTMB;
    else
        return 0;
    i->vvvv = vvvv;
    p = operand(p + 5, i, r, x, b, 64);
    if (i->op == VSHUFI64X2)
        i->imm = *p++;
    i->len = p - code;
    return 1;
}

/* The place of register n (0 is rax) in the frame that the stub leaves. */
static const int PLACE[16] = {14, 13, 12, 11, 17, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0};

static uint8_t *address(const struct insn *i, const struct site *s, const uint64_t *frame) {
    uint64_t a = (uint64_t)i->disp;
    if (i->base == -2)
        a += (uint64_t)(s->at + i->len);
    else if (i->base >= 0)
        a += frame[PLACE[i->base]];
    if (i->index >= 0)
        a += frame[PLACE[i->index]] << i->scale;
    return (uint8_t *)a;
}

void emulate(uint64_t *frame) __attribute__((used));
void emulate(uint64_t *frame) {
    const struct site *s = &sites[frame[16]];
    const struct insn *i = &s->insn;
    uint8_t source[64], out[64];
    counts[1]++;
    resume = s->at + i->len;
    if (i->op == KMOVQ) {
        frame[PLACE[i->reg]] = kreg[i->rm];
        return;
    }
    if (i->op == VMOV_STORE) {
        if (i->mem) {
            uint8_t *to = address(i, s, frame);
            if ((uintptr_t)to & 63)
                crash(SIGSEGV);
            memcpy(to, zmm[i->reg], 64);
        } else {
            memmove(zmm[i->rm], zmm[i->reg], 64);
        }
        return;
    }
    if (i->mem) {
        const uint8_t *from = address(i, s, frame);
        if (i->op == VMOV_LOAD && ((uintptr_t)from & 63))
            crash(SIGSEGV);
        memcpy(source, from, 64);
    } else {
        memcpy(source, zmm[i->rm], 64);
    }
    const uint8_t *first = zmm[i->vvvv];
    switch (i->op) {
    case VMOV_LOAD:
        memcpy(out, source, 64);
        break;
    case VPXORD:
        for (int n = 0; n < 64; n++)
            out[n] = first[n] ^ source[n];
        break;
    case VPSUBB:
        for (int n = 0; n < 64; n++)
            out[n] = (uint8_t)(first[n] - source[n]);
        break;
    case VSHUFI64X2:
        /* four lanes of 128 bits: two from the first source, two from the second */
        for (int lane = 0; lane < 4; lane++)
            memcpy(out + 16 * lane, (lane < 2 ? first : source) + 16 * (i->imm >> 2 * lane & 3), 16);
        break;
    case VPTESTMB: {
        uint64_t mask = 0;
        for (int n = 0; n < 64; n++)
            mask |= (uint64_t)((first[n] & source[n]) != 0) << n;
        kreg[i->reg] = mask;
        return;
    }
    default:
        crash(SIGILL);
    }
    memcpy(zmm[i->reg], out, 64);
}

#define EACH_YMM(line) \
    line(0, 0) line(1, 64) line(2, 128) line(3, 192) line(4, 256) line(5, 320) line(6, 384) \
    line(7, 448) line(8, 512) line(9, 576) line(10, 640) line(11, 704) line(12, 768) \
    line(13, 832) line(14, 896) line(15, 960)
#define SAVE(n, at) "vmovdqu %ymm" #n ", zmm+" #at "(%rip)\n"
#define LOAD(n, at) "vmovdqu zmm+" #at "(%rip), %ymm" #n "\n"

/* Every stub comes here, on our own stack, with the number of its site and the
 * program's stack pointer pushed. No flag has been changed yet. */
void common(void);
__asm__(
    ".text\n"
    "common:\n"
    "pushfq\n"
    "push %rax\n push %rcx\n push %rdx\n push %rbx\n push %rbp\n push %rsi\n push %rdi\n"
    "push %r8\n push %r9\n push %r10\n push %r11\n push %r12\n push %r13\n push %r14\n push %r15\n"
    "cld\n"
    EACH_YMM(SAVE)
    "mov %rsp, %rdi\n"
    "call emulate\n"
    EACH_YMM(LOAD)
    "pop %r15\n pop %r14\n pop %r13\n pop %r12\n pop %r11\n pop %r10\n pop %r9\n pop %r8\n"
    "pop %rdi\n pop %rsi\n pop %rbp\n pop %rbx\n pop %rdx\n pop %rcx\n pop %rax\n"
    "popfq\n"
    "lea 8(%rsp), %rsp\n"
    "pop %rsp\n"
    "jmp *resume(%rip)\n");

/* Writes an instruction that ends in a 32-bit offset to `target`. */
static uint8_t *relative(uint8_t *p, const char *opcode, int length, const uint8_t *target) {
    memcpy(p, opcode, length);
    p += length;
    int32_t offset = (int32_t)(target - (p + 4));
    memcpy(p, &offset, 4);
    return p + 4;
}

static struct site *make_site(uint8_t *at, const struct insn *insn) {
    if (site_count == SITES)
        die("too many AVX-512 instructions in this program");
    int number = site_count++;
    struct site *s = &sites[number];
    s->at = at;
    s->insn = *insn;
    s->stub = stubs + number * STUB;
    uint8_t *p = s->stub;
    p = relative(p, "\x48\x89\x25", 3, cell);      /* mov [cell], rsp */
    p = relative(p, "\x48\x8d\x25", 3, stack_top); /* lea rsp, [stack_top] */
    p = relative(p, "\xff\x35", 2, cell);          /* push qword [cell] */
    *p++ = 0x68;                                   /* push the number */
    memcpy(p, &number, 4);
    p += 4;
    memcpy(p, "\xff\x25\0\0\0\0", 6);              /* jmp [what follows] */
    p += 6;
    void (*to)(void) = common;
    memcpy(p, &to, 8);
    return s;
}

/* Puts a jump to the stub in the place of the instruction, in memory only. */
static void patch(struct site *s) {
    uint8_t jump[16];
    int32_t offset = (int32_t)(s->stub - (s->at + 5));
    memset(jump, 0x90, sizeof jump);
    jump[0] = 0xE9;
    memcpy(jump + 1, &offset, 4);
    uintptr_t page = (uintptr_t)s->at & ~(uintptr_t)4095;
    size_t length = (uintptr_t)s->at + s->insn.len - page;
    if (mprotect((void *)page, length, PROT_READ | PROT_WRITE | PROT_EXEC) != 0)
        die("cannot write to the program's code in memory");
    memcpy(s->at, jump, s->insn.len);
}

static void refused(int sig, siginfo_t *info, void *context) {
    ucontext_t *u = context;
    uint8_t *at = (uint8_t *)u->uc_mcontext.gregs[REG_RIP];
    struct insn insn;
    if (info->si_code <= 0) /* sent with kill(), not by the processor */
        crash(sig);
    counts[0]++;
    if (syscall(SYS_gettid) != main_thread) {
        say("avx512run: the program has more than one thread\n");
        crash(sig);
    }
    struct site *s = NULL;
    for (int n = 0; n < site_count && !s; n++)
        if (sites[n].at == at)
            s = &sites[n];
    if (!s) {
        if (!decode(at, &insn)) {
            char text[128];
            snprintf(text, sizeof text,
                     "avx512run: refused instruction at %p is not one that is emulated:"
                     " %02x %02x %02x %02x %02x %02x\n",
                     (void *)at, at[0], at[1], at[2], at[3], at[4], at[5]);
            say(text);
            crash(sig);
        }
        s = make_site(at, &insn);
        if (!trap_only)
            patch(s);
    }
    u->uc_mcontext.gregs[REG_RIP] = (greg_t)s->stub;
}

/* Maps the loadable parts of a static program and returns its entry. */
static uint64_t load(const char *name) {
    int fd = open(name, O_RDONLY | O_CLOEXEC);
    if (fd < 0)
        die("cannot open the program");
    struct stat status;
    if (fstat(fd, &status) != 0 || status.st_size < (off_t)sizeof(Elf64_Ehdr))
        die("not an ELF program");
    const uint8_t *file = mmap(NULL, status.st_size, PROT_READ, MAP_PRIVATE, fd, 0);
    if (file == MAP_FAILED)
        die("cannot read the program");
    Elf64_Ehdr head;
    memcpy(&head, file, sizeof head);
    if (memcmp(head.e_ident, ELFMAG, 4) != 0 || head.e_ident[EI_CLASS] != ELFCLASS64
        || head.e_machine != EM_X86_64 || head.e_type != ET_EXEC
        || head.e_phentsize != sizeof(Elf64_Phdr)
        || head.e_phoff + (uint64_t)head.e_phnum * sizeof(Elf64_Phdr) > (uint64_t)status.st_size)
        die("not a static x86-64 program");
    for (int n = 0; n < head.e_phnum; n++) {
        Elf64_Phdr part;
        memcpy(&part, file + head.e_phoff + n * sizeof part, sizeof part);
        if (part.p_type == PT_INTERP)
            die("not a static program");
        if (part.p_type != PT_LOAD)
            continue;
        if (part.p_filesz > part.p_memsz || part.p_offset + part.p_filesz > (uint64_t)status.st_size)
            die("broken program header");
        uint64_t start = part.p_vaddr & ~4095ULL;
        uint64_t length = part.p_vaddr + part.p_memsz - start;
        uint8_t *to = mmap((void *)start, length, PROT_READ | PROT_WRITE,
                           MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0);
        if (to != (void *)start)
            die("cannot map the program at its address (memory limit, or the address is taken)");
        memcpy((void *)part.p_vaddr, file + part.p_offset, part.p_filesz);
        int may = (part.p_flags & PF_R ? PROT_READ : 0) | (part.p_flags & PF_W ? PROT_WRITE : 0)
                  | (part.p_flags & PF_X ? PROT_EXEC : 0);
        mprotect(to, length, may);
    }
    close(fd);
    return head.e_entry;
}

/* Starts the program on a new stack with cleared registers, like the kernel. */
static void start(uint64_t entry, int argc, char **argv) {
    size_t size = 8 << 20;
    uint8_t *stack = mmap(NULL, size + 4096, PROT_READ | PROT_WRITE,
                          MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (stack == MAP_FAILED || mprotect(stack, 4096, PROT_NONE) != 0)
        die("no memory for the program's stack");
    /* argc, argv, NULL, no environment, NULL, the end of the auxiliary list */
    size_t words = 1 + argc + 1 + 1 + 2;
    uint64_t *top = (uint64_t *)(((uintptr_t)stack + 4096 + size - 8 * words) & ~(uintptr_t)15);
    top[0] = argc;
    for (int n = 0; n < argc; n++)
        top[1 + n] = (uint64_t)argv[n];
    memset(top + 1 + argc, 0, 8 * 4);
    static uint64_t go[2];
    go[0] = (uint64_t)top;
    go[1] = entry;
    __asm__ volatile(
        "vzeroall\n"
        "mov (%%rax), %%rsp\n"
        "pushq 8(%%rax)\n"
        "xor %%eax, %%eax\n xor %%ebx, %%ebx\n xor %%ecx, %%ecx\n xor %%edx, %%edx\n"
        "xor %%esi, %%esi\n xor %%edi, %%edi\n xor %%ebp, %%ebp\n"
        "xor %%r8d, %%r8d\n xor %%r9d, %%r9d\n xor %%r10d, %%r10d\n xor %%r11d, %%r11d\n"
        "xor %%r12d, %%r12d\n xor %%r13d, %%r13d\n xor %%r14d, %%r14d\n xor %%r15d, %%r15d\n"
        "ret\n"
        :
        : "a"(go)
        : "memory");
    __builtin_unreachable();
}

int main(int argc, char **argv) {
    const char *stats = NULL;
    int n = 1;
    for (; n < argc; n++) {
        if (strcmp(argv[n], "--trap") == 0)
            trap_only = 1;
        else if (strcmp(argv[n], "--stats") == 0 && n + 1 < argc)
            stats = argv[++n];
        else
            break;
    }
    if (n >= argc)
        die("usage: avx512run [--trap] [--stats <file>] <program> [argument...]");
    if (stats) {
        int fd = open(stats, O_RDWR | O_CREAT | O_TRUNC, 0644);
        if (fd < 0 || ftruncate(fd, sizeof unused_counts) != 0)
            die("cannot write the file of --stats");
        counts = mmap(NULL, sizeof unused_counts, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
        if (counts == MAP_FAILED)
            die("cannot map the file of --stats");
        close(fd);
    }
    uint64_t entry = load(argv[n]);

    /* the stubs, a word for the program's stack pointer, and our own stack */
    size_t size = SITES * STUB + 4096 + STUB_STACK;
    stubs = mmap(STUBS_AT, size, PROT_READ | PROT_WRITE | PROT_EXEC,
                 MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0);
    if (stubs != STUBS_AT)
        die("cannot map the stubs");
    cell = stubs + SITES * STUB;
    stack_top = stubs + size;

    static uint8_t signal_stack[64 * 1024];
    stack_t other = {.ss_sp = signal_stack, .ss_size = sizeof signal_stack};
    struct sigaction action = {.sa_sigaction = refused, .sa_flags = SA_SIGINFO | SA_ONSTACK};
    main_thread = syscall(SYS_gettid);
    if (sigaltstack(&other, NULL) != 0 || sigaction(SIGILL, &action, NULL) != 0)
        die("cannot take over SIGILL");
    start(entry, argc - n, argv + n);
}
