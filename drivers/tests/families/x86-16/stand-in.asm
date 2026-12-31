; A 16-bit stand-in that knows no chess. It prints the start position, waits for
; four keys and then does what HOW says: 1 ok, 2 illegal, 3 wrong result,
; 4 silence, 5 crash, 6 endless output. See ../README.md.
;
;   nasm -f bin -DHOW=1 stand-in.asm -o stand-in.com

        cpu 8086
        org 0x100

game:   call show
wait_move:
        mov cx,4
key:    mov ah,0
        int 0x16
        loop key
%if HOW = 4
        jmp $
%elif HOW = 5
        int 0x21                ; not provided
%elif HOW = 6
flood:  mov si,words
        call print
        jmp flood
%else
        mov si,e2               ; the typed e2e4
        mov di,e4
        call move
  %if HOW = 2
        mov si,a1
        mov di,a8
  %else
        mov si,e7
        mov di,e5
  %endif
        call move
        call show
  %if HOW = 3
        mov si,resigned
        call print
  %endif
        jmp wait_move
%endif

; A square of the board below, rank 8 first, eight bytes and a zero for each.
%define square(file,rank) (board + (8 - rank) * 9 + file)

move:   mov al,[si]
        mov byte [si],'.'
        mov [di],al
        ret

show:   mov si,board
        mov cx,8
row:    call print
        loop row
        ret

print:  lodsb
        cmp al,0
        je printed
        mov ah,0x0e
        int 0x10
        jmp print
printed:
        mov ax,0x0e0a
        int 0x10
        ret

board:  db "rnbqkbnr",0,"pppppppp",0,"........",0,"........",0
        db "........",0,"........",0,"PPPPPPPP",0,"RNBQKBNR",0
resigned: db "resigned",0
words:  db "no board here",0

a1      equ square(0,1)
a8      equ square(0,8)
e2      equ square(4,2)
e4      equ square(4,4)
e5      equ square(4,5)
e7      equ square(4,7)
