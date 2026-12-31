/* Tests drivers/x86-64/avx512run.c against a plain description of the
 * instructions that it carries out.
 *
 *     forms <avx512run> <nasm> <empty folder>
 *
 * It writes assembly programs that run random instructions of every supported
 * form, assembles them with nasm, runs them through the helper (with and
 * without --trap) and compares all that they wrote with what the description
 * below gives. It also checks exit statuses, input, output and crashes.
 */
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

#define CODE 0x400000UL
#define DATA 0x1000000UL /* random input, 4096 bytes */
#define WORK 0x1001000UL /* written by stores, 4096 bytes */
#define LOG 0x1002000UL
#define LOG_SIZE (1 << 20)

static const char *GPR[16] = {"rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi",
                              "r8",  "r9",  "r10", "r11", "r12", "r13", "r14", "r15"};

/* The description: registers, mask registers and memory as arrays. */
static uint8_t Z[32][64], M[8192], expected[LOG_SIZE];
static uint64_t K[8];
static size_t logged;
static FILE *out;

static void describe_vpxord(uint8_t *d, const uint8_t *a, const uint8_t *b) {
    for (int i = 0; i < 16; i++) {
        uint32_t x, y;
        memcpy(&x, a + 4 * i, 4);
        memcpy(&y, b + 4 * i, 4);
        x ^= y;
        memcpy(d + 4 * i, &x, 4);
    }
}
static void describe_vpsubb(uint8_t *d, const uint8_t *a, const uint8_t *b) {
    for (int i = 0; i < 64; i++)
        d[i] = (uint8_t)(a[i] - b[i]);
}
static void describe_vshufi64x2(uint8_t *d, const uint8_t *a, const uint8_t *b, int imm) {
    memcpy(d + 0, a + 16 * ((imm >> 0) & 3), 16);
    memcpy(d + 16, a + 16 * ((imm >> 2) & 3), 16);
    memcpy(d + 32, b + 16 * ((imm >> 4) & 3), 16);
    memcpy(d + 48, b + 16 * ((imm >> 6) & 3), 16);
}
static uint64_t describe_vptestmb(const uint8_t *a, const uint8_t *b) {
    uint64_t k = 0;
    for (int i = 0; i < 64; i++)
        if (a[i] & b[i])
            k |= 1ULL << i;
    return k;
}

static int any(int n) { return rand() % n; }

static void record(const void *bytes, size_t n) {
    memcpy(expected + logged, bytes, n);
    logged += n;
}

/* Chooses a memory operand for the 64 bytes at `address`. Writes the lines
 * that set its registers, and its text into `text`. */
static void memory(uint64_t address, char *text, int *used) {
    int base, index, scale = 1 << any(4), form = any(7);
    do
        base = any(16);
    while (base == 0 && 0);
    do
        index = any(16);
    while (index == 4 || index == base);
    int far = (any(2) ? 1 : -1) * (64 * (1 + any(100)));
    int odd = (any(2) ? 1 : -1) * (1 + any(5000));
    int step = 1 + any(40);
    *used = 0;
    switch (form) {
    case 0: /* [base], with rsp, rbp, r12 and r13 among them */
        fprintf(out, "mov %s, 0x%lx\n", GPR[base], address);
        sprintf(text, "[%s]", GPR[base]);
        *used = 1 << base;
        break;
    case 1: /* an 8-bit displacement, which the encoding multiplies by 64 */
        fprintf(out, "mov %s, 0x%lx\n", GPR[base], address - far);
        sprintf(text, "[%s%+d]", GPR[base], far);
        *used = 1 << base;
        break;
    case 2: /* a 32-bit displacement */
        fprintf(out, "mov %s, 0x%lx\n", GPR[base], address - odd);
        sprintf(text, "[%s%+d]", GPR[base], odd);
        *used = 1 << base;
        break;
    case 3: /* base and index */
        fprintf(out, "mov %s, 0x%lx\n", GPR[base], address - far - (uint64_t)step * scale);
        fprintf(out, "mov %s, %d\n", GPR[index], step);
        sprintf(text, "[%s+%s*%d%+d]", GPR[base], GPR[index], scale, far);
        *used = 1 << base | 1 << index;
        break;
    case 4: /* an index and no base */
        fprintf(out, "mov %s, %d\n", GPR[index], step);
        sprintf(text, "[abs %s*%d+0x%lx]", GPR[index], scale, address - (uint64_t)step * scale);
        *used = 1 << index;
        break;
    case 5: /* relative to the next instruction */
        sprintf(text, "[rel $$+0x%lx]", address - CODE);
        break;
    default: /* a plain address */
        sprintf(text, "[abs 0x%lx]", address);
        break;
    }
}

static uint8_t *model(uint64_t address) { return M + (address - DATA); }

static void one_instruction(void) {
    char mem[96];
    int op = any(9), used = 0, canary;
    int d = any(32), a = any(32), b = any(32), k = any(8), r = any(16), imm = any(256);
    int in_memory = any(2);
    uint64_t aligned = DATA + 64 * any(64);
    if (any(3) == 0)
        aligned = WORK + 64 * any(64);
    uint64_t loose = any(2) ? aligned : aligned + any(64);
    if (loose + 64 > WORK + 4096)
        loose = aligned;
    uint8_t source[64], result[64];
    unsigned flags = (unsigned)rand() & 0xCD5; /* CF PF AF ZF SF DF OF */
    uint64_t canary_value = (uint64_t)rand() << 31 | rand();
    fprintf(out, "mov [abs keep_rsp], rsp\npush 0x%x\npopfq\n", flags | 0x202);
    switch (op) {
    case 0: /* vpxord, vpsubb, vshufi64x2 */
    case 1:
    case 2: {
        const char *name = op == 0 ? "vpxord" : op == 1 ? "vpsubb" : "vshufi64x2";
        if (in_memory) {
            memory(loose, mem, &used);
            memcpy(source, model(loose), 64);
            fprintf(out, "%s zmm%d, zmm%d, %s", name, d, a, mem);
        } else {
            memcpy(source, Z[b], 64);
            fprintf(out, "%s zmm%d, zmm%d, zmm%d", name, d, a, b);
        }
        if (op == 2)
            fprintf(out, ", 0x%x", imm);
        fprintf(out, "\n");
        if (op == 0)
            describe_vpxord(result, Z[a], source);
        else if (op == 1)
            describe_vpsubb(result, Z[a], source);
        else
            describe_vshufi64x2(result, Z[a], source, imm);
        memcpy(Z[d], result, 64);
        break;
    }
    case 3: /* vmovdqa64, load or register to register */
        if (in_memory) {
            memory(aligned, mem, &used);
            memcpy(Z[d], model(aligned), 64);
            fprintf(out, "vmovdqa64 zmm%d, %s\n", d, mem);
        } else {
            memmove(Z[d], Z[b], 64);
            if (any(2))
                fprintf(out, "vmovdqa64 zmm%d, zmm%d\n", d, b);
            else /* the other encoding of the same move, which nasm does not choose */
                fprintf(out, "db 0x62, 0x%x, 0xfd, 0x48, 0x7f, 0x%x\n",
                        1 | !(b >> 3 & 1) << 7 | !(d >> 4 & 1) << 6 | !(d >> 3 & 1) << 5 | !(b >> 4 & 1) << 4,
                        0xc0 | (b & 7) << 3 | (d & 7));
        }
        break;
    case 4: { /* vmovdqa64, store */
        uint64_t to = WORK + 64 * any(64);
        memory(to, mem, &used);
        memcpy(model(to), Z[d], 64);
        fprintf(out, "vmovdqa64 %s, zmm%d\n", mem, d);
        break;
    }
    case 5: /* vptestmb */
        if (in_memory) {
            memory(loose, mem, &used);
            memcpy(source, model(loose), 64);
            fprintf(out, "vptestmb k%d, zmm%d, %s\n", k, a, mem);
        } else {
            memcpy(source, Z[b], 64);
            fprintf(out, "vptestmb k%d, zmm%d, zmm%d\n", k, a, b);
        }
        K[k] = describe_vptestmb(Z[a], source);
        break;
    case 6: /* kmovq */
        fprintf(out, "kmovq %s, k%d\n", GPR[r], k);
        used = 1 << r;
        break;
    case 7: /* a legacy SSE write keeps the upper bits of the register */
        fprintf(out, "movdqu xmm%d, [abs 0x%lx]\n", d & 15, loose);
        memcpy(Z[d & 15], model(loose), 16);
        break;
    default: /* the processor reads the low half itself */
        break;
    }
    do
        canary = any(16);
    while (canary == 4 || (used & 1 << canary));
    /* rsp first, then what the instruction wrote, the flags and a canary */
    if (op == 6)
        fprintf(out, "mov [abs keep_r], %s\n", GPR[r]);
    fprintf(out, "mov rsp, [abs keep_rsp]\n");
    fprintf(out, "pushfq\npop qword [abs 0x%lx]\ncld\n", LOG + logged);
    uint64_t f = flags | 0x202;
    record(&f, 8);
    if (op == 6) {
        fprintf(out, "push qword [abs keep_r]\npop qword [abs 0x%lx]\n", LOG + logged);
        record(&K[k], 8);
    }
    fprintf(out, "mov %s, 0x%lx\n", GPR[canary], canary_value);
    fprintf(out, "mov [abs 0x%lx], %s\n", LOG + logged, GPR[canary]);
    record(&canary_value, 8);
    /* log addresses are not aligned, so go through an aligned buffer */
    if (op == 0 || op == 1 || op == 2 || op == 3 || op == 7) {
        int reg = op == 7 ? d & 15 : d;
        fprintf(out, "vmovdqa64 [abs keep_z], zmm%d\n", reg);
        fprintf(out, "mov rsi, keep_z\nmov rdi, 0x%lx\nmov rcx, 64\nrep movsb\n", LOG + logged);
        record(Z[reg], 64);
    } else if (op == 8) {
        fprintf(out, "vmovdqu [abs 0x%lx], ymm%d\n", LOG + logged, d & 15);
        record(Z[d & 15], 32);
    } else if (op == 5) {
        fprintf(out, "kmovq rax, k%d\nmov [abs 0x%lx], rax\n", k, LOG + logged);
        record(&K[k], 8);
    }
}

static const char *HEADER =
    "bits 64\ndefault abs\norg 0x400000\n"
    "db 0x7F, 'ELF', 2, 1, 1, 0\ndq 0\ndw 2, 0x3E\ndd 1\ndq _start\ndq 64\ndq 0\ndd 0\n"
    "dw 64, 56, 1, 0, 0, 0\n"
    "dd 1, 7\ndq 0, $$, $$\ndq fend - $$\ndq 0x2000000\ndq 0x1000\n"
    "_start:\n";

static const char *PROGRAM_END =
    "mov eax, 60\nxor edi, edi\nsyscall\n";

static void footer(const uint8_t *data) {
    fprintf(out, "align 64\nkeep_z: times 64 db 0\nkeep_rsp: dq 0\nkeep_r: dq 0\n");
    if (data) {
        fprintf(out, "align 64\nimage:\n");
        for (int i = 0; i < 4096; i++)
            fprintf(out, "db %d\n", data[i]);
    }
    fprintf(out, "fend:\n");
}

static int assemble(const char *nasm, const char *name) {
    char command[1024];
    snprintf(command, sizeof command, "%s -f bin -o %s %s.asm && chmod +x %s", nasm, name, name, name);
    return system(command) == 0;
}

/* Runs helper [--trap] program with input, returns the status of waitpid. */
static int run(const char *helper, int trap, const char *program, const char *input,
               uint8_t *output, size_t size, size_t *got, char *errors, size_t errors_size) {
    int in[2], to[2], err[2];
    if (pipe(in) || pipe(to) || pipe(err))
        exit(2);
    pid_t pid = fork();
    if (pid == 0) {
        dup2(in[0], 0);
        dup2(to[1], 1);
        dup2(err[1], 2);
        close(in[1]);
        close(to[0]);
        close(err[0]);
        if (trap)
            execl(helper, helper, "--trap", program, (char *)NULL);
        else
            execl(helper, helper, program, (char *)NULL);
        _exit(99);
    }
    close(in[0]);
    close(to[1]);
    close(err[1]);
    if (write(in[1], input, strlen(input)) < 0)
        exit(2);
    close(in[1]);
    *got = 0;
    ssize_t n;
    while (*got < size && (n = read(to[0], output + *got, size - *got)) > 0)
        *got += n;
    size_t e = 0;
    while (e + 1 < errors_size && (n = read(err[0], errors + e, errors_size - 1 - e)) > 0)
        e += n;
    errors[e] = 0;
    close(to[0]);
    close(err[0]);
    int status;
    waitpid(pid, &status, 0);
    return status;
}

static int failures;
static void check(int good, const char *what) {
    if (!good) {
        failures++;
        printf("FAIL %s\n", what);
    }
}

/* One small program: `body`, then exit. */
static void small(const char *nasm, const char *name, const char *body) {
    char path[256];
    snprintf(path, sizeof path, "%s.asm", name);
    out = fopen(path, "w");
    fprintf(out, "%s%sfend:\n", HEADER, body);
    fclose(out);
    check(assemble(nasm, name), name);
}

int main(int argc, char **argv) {
    if (argc != 4 || chdir(argv[3])) {
        fprintf(stderr, "usage: forms <avx512run> <nasm> <empty folder>\n");
        return 2;
    }
    const char *helper = argv[1], *nasm = argv[2];
    static uint8_t got_bytes[LOG_SIZE], data[4096];
    char errors[512], what[1024];
    size_t got;
    long instructions = 0;
    const int programs = 40, each = 400;
    for (int seed = 1; seed <= programs; seed++) {
        srand(seed);
        for (int i = 0; i < 4096; i++) /* many zero bytes, for vptestmb */
            data[i] = any(4) == 0 ? 0 : any(3) == 0 ? 1 << any(8) : any(256);
        memset(M, 0, sizeof M);
        memcpy(M, data, 4096);
        memset(Z, 0, sizeof Z);
        memset(K, 0, sizeof K);
        logged = 0;
        char name[32];
        sprintf(name, "random%d", seed);
        char path[64];
        sprintf(path, "%s.asm", name);
        out = fopen(path, "w");
        fprintf(out, "%smov rsi, image\nmov rdi, 0x%lx\nmov rcx, 4096\nrep movsb\n", HEADER, DATA);
        for (int i = 0; i < 32; i++) {
            fprintf(out, "vmovdqa64 zmm%d, [abs 0x%lx]\n", i, DATA + 64 * i);
            memcpy(Z[i], data + 64 * i, 64);
        }
        for (int i = 0; i < each; i++)
            one_instruction();
        instructions += each;
        /* every register at the end, and the written memory */
        for (int i = 0; i < 32; i++) {
            fprintf(out, "vmovdqa64 [abs keep_z], zmm%d\n", i);
            fprintf(out, "mov rsi, keep_z\nmov rdi, 0x%lx\nmov rcx, 64\nrep movsb\n", LOG + logged);
            record(Z[i], 64);
        }
        fprintf(out, "mov rsi, 0x%lx\nmov rdi, 0x%lx\nmov rcx, 4096\nrep movsb\n", WORK, LOG + logged);
        record(M + 4096, 4096);
        fprintf(out, "mov eax, 1\nmov edi, 1\nmov rsi, 0x%lx\nmov edx, %zu\nsyscall\n%s", LOG, logged, PROGRAM_END);
        footer(data);
        fclose(out);
        if (!assemble(nasm, name)) {
            check(0, name);
            continue;
        }
        for (int trap = 0; trap < 2; trap++) {
            int status = run(helper, trap, name, "", got_bytes, sizeof got_bytes, &got, errors, sizeof errors);
            sprintf(what, "%s%s: status %d, %zu of %zu bytes %s", name, trap ? " --trap" : "", status,
                    got, logged, errors);
            check(status == 0 && got == logged, what);
            size_t at = 0;
            while (at < logged && at < got && got_bytes[at] == expected[at])
                at++;
            sprintf(what, "%s%s: differs at byte %zu", name, trap ? " --trap" : "", at);
            check(at == logged, what);
        }
    }
    printf("%d programs, %ld random instructions, each run patched and with --trap\n", programs, instructions);

    /* the same site many times, with other registers' values each time */
    small(nasm, "loop",
          "mov r12d, 100000\nmov rbx, 0x1000000\n"
          ".l: mov qword [rbx], r12\nvmovdqa64 zmm17, [rbx]\nvpxord zmm18, zmm18, zmm17\n"
          "dec r12d\njnz .l\nvmovdqa64 [rbx+64], zmm18\n"
          "mov eax, 1\nmov edi, 1\nlea rsi, [rbx+64]\nmov edx, 8\nsyscall\n"
          "mov eax, 60\nxor edi, edi\nsyscall\n");
    {
        uint64_t x = 0, y;
        for (uint64_t i = 100000; i; i--)
            x ^= i;
        int status = run(helper, 0, "loop", "", got_bytes, 64, &got, errors, sizeof errors);
        memcpy(&y, got_bytes, 8);
        check(status == 0 && got == 8 && x == y, "loop: 100000 passes");
    }

    /* input, output and exit status */
    small(nasm, "echo",
          "vpxord zmm0, zmm0, zmm0\n"
          "xor eax, eax\nxor edi, edi\nmov rsi, 0x1000000\nmov edx, 100\nsyscall\n"
          "mov edx, eax\nmov eax, 1\nmov edi, 1\nsyscall\nmov eax, 60\nmov edi, 7\nsyscall\n");
    int status = run(helper, 0, "echo", "hello\n", got_bytes, 100, &got, errors, sizeof errors);
    check(WIFEXITED(status) && WEXITSTATUS(status) == 7, "exit status 7");
    check(got == 6 && memcmp(got_bytes, "hello\n", 6) == 0, "input and output");

    /* crashes stay crashes */
    static const struct {
        const char *name, *body;
        int sig, message;
    } CRASHES[] = {
        {"unaligned_load", "mov rbx, 0x1000001\nvmovdqa64 zmm0, [rbx]\n", SIGSEGV, 0},
        {"unaligned_store", "mov rbx, 0x1000020\nvmovdqa64 [rbx], zmm0\n", SIGSEGV, 0},
        {"unmapped", "mov rbx, 0x10\nvpsubb zmm0, zmm0, [rbx]\n", SIGSEGV, 0},
        {"null_write", "vpxord zmm0, zmm0, zmm0\nmov byte [0], 1\n", SIGSEGV, 0},
        {"divide", "vpxord zmm0, zmm0, zmm0\nxor ecx, ecx\ndiv ecx\n", SIGFPE, 0},
        {"ud2", "ud2\n", SIGILL, 1},
        {"vpaddb", "vpaddb zmm0, zmm0, zmm0\n", SIGILL, 1},
        {"masked", "vpsubb zmm0{k1}, zmm0, zmm0\n", SIGILL, 1},
        {"zeroing", "vpsubb zmm0{k1}{z}, zmm0, zmm0\n", SIGILL, 1},
        {"broadcast", "vpxord zmm0, zmm0, [rel _start]{1to16}\n", SIGILL, 1},
        {"ymm_form", "vpxord ymm0, ymm0, ymm0\n", SIGILL, 1},
        {"xmm_form", "vpxord xmm0, xmm0, xmm0\n", SIGILL, 1},
        {"vpxorq", "vpxorq zmm0, zmm0, zmm0\n", SIGILL, 1},
        {"vmovdqa32", "vmovdqa32 zmm0, zmm0\n", SIGILL, 1},
        {"vmovdqu64", "vmovdqu64 zmm0, zmm0\n", SIGILL, 1},
        {"vshufi32x4", "vshufi32x4 zmm0, zmm0, zmm0, 0\n", SIGILL, 1},
        {"vptestmw", "vptestmw k1, zmm0, zmm0\n", SIGILL, 1},
        {"vptestnmb", "vptestnmb k1, zmm0, zmm0\n", SIGILL, 1},
        {"kmovd", "kmovd eax, k1\n", SIGILL, 1},
        {"kmovq_to_mask", "kmovq k1, rax\n", SIGILL, 1},
        {"fs_prefix", "vpxord zmm0, zmm0, [fs:0]\n", SIGILL, 1},
    };
    for (size_t i = 0; i < sizeof CRASHES / sizeof *CRASHES; i++) {
        small(nasm, CRASHES[i].name, CRASHES[i].body);
        for (int trap = 0; trap < 2; trap++) {
            status = run(helper, trap, CRASHES[i].name, "", got_bytes, 100, &got, errors, sizeof errors);
            sprintf(what, "%s: status %d %s", CRASHES[i].name, status, errors);
            check(WIFSIGNALED(status) && WTERMSIG(status) == CRASHES[i].sig, what);
            check(!CRASHES[i].message || strstr(errors, "not one that is emulated"), what);
        }
    }
    printf("%zu kinds of crash and refusal, exit status, input and output\n",
           sizeof CRASHES / sizeof *CRASHES);
    printf("%s: %d failed\n", failures ? "FAIL" : "ok", failures);
    return failures != 0;
}
