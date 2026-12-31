; Stand-in for the x86-64 family: a program without a C library that sends set
; answers. It knows no chess. The first argument says how it behaves after "go":
; ok, illegal, wrong-ruling, silence, crash or flood.
; It clears an AVX-512 register once, so that it also shows the helper
; drivers/x86-64/avx512run.c at work. Build it with -DPLAIN to leave that out.
bits 64
default abs
org 0x400000

db 0x7F, "ELF", 2, 1, 1, 0
dq 0
dw 2, 0x3E
dd 1
dq _start, 64, 0
dd 0
dw 64, 56, 1, 0, 0, 0
dd 1, 7
dq 0, $$, $$, fend - $$, bssend - $$, 0x1000

%macro say 1
    mov esi, %1
    mov edx, %1 %+ _end - %1
    call print
%endmacro

_start:
    mov rax, [rsp + 16]         ; argv[1]
    mov al, [rax]
    mov [how], al
%ifndef PLAIN
    vpxord zmm0, zmm0, zmm0
%endif
line:
    xor ebx, ebx                ; length
.next:
    xor eax, eax                ; read one byte
    xor edi, edi
    lea rsi, [buf + rbx]
    mov edx, 1
    syscall
    test rax, rax
    jle quit
    cmp byte [buf + rbx], 10
    je .got
    cmp ebx, 4000
    jae .next
    inc ebx
    jmp .next
.got:
    mov eax, [buf]
    cmp eax, `uci\n`
    jne .a
    say uciok
    jmp line
.a: cmp eax, 'isre'
    jne .b
    say readyok
    jmp line
.b: cmp eax, 'quit'
    je quit
    cmp ax, 'go'
    jne line

    mov al, [how]
    cmp al, 'i'
    je illegal
    cmp al, 'w'
    je wrong
    cmp al, 's'
    je line                     ; silence: it reads on and says nothing
    cmp al, 'c'
    je crash
    cmp al, 'f'
    je flood
    say right
    jmp line
illegal:
    say bad
    jmp line
wrong:
    say ruling
    say right
    jmp line
crash:
    mov byte [0], 1
flood:
    say noise
    jmp flood
quit:
    mov eax, 60
    xor edi, edi
    syscall
print:
    mov eax, 1
    mov edi, 1
    syscall
    ret

uciok:   db "uciok", 10
uciok_end:
readyok: db "readyok", 10
readyok_end:
right:   db "bestmove e7e5", 10
right_end:
bad:     db "bestmove a1a8", 10
bad_end:
ruling:  db "result: checkmate", 10
ruling_end:
noise:   db "info string noise", 10
noise_end:
fend:
absolute 0x401000
how:     resb 1
buf:     resb 4096
bssend:
