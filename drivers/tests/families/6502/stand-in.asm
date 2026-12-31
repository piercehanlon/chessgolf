; A stand-in for the 6502 family: it talks over the same serial chip as the lead
; engine and sends set answers. It knows no chess. The first letters it gets,
; up to ";", choose the behaviour: ok, illegal, wrong-ruling, silence, crash or
; flood.
DATA    =       $7F70
STATUS  =       $7F71

        *=$1000
        JSR     GET
        STA     $00             ; the first letter
SKIP    JSR     GET
        CMP     #";"
        BNE     SKIP

WAIT    JSR     GET             ; typed moves are read and dropped
        CMP     #"P"            ; "go"
        BNE     WAIT
        LDA     $00
        CMP     #"s"
        BEQ     WAIT            ; silence
        CMP     #"c"
        BEQ     CRASH
        CMP     #"f"
        BEQ     FLOOD
        CMP     #"i"
        BEQ     ILLEGAL
        CMP     #"w"
        BNE     RIGHT
        LDX     #CLAIM-TEXT
        JSR     SAY
RIGHT   LDX     #E7E5-TEXT
        JSR     SAY
        JMP     WAIT
ILLEGAL LDX     #A1A8-TEXT
        JSR     SAY
        JMP     WAIT
CRASH   db      $02             ; an undocumented instruction
FLOOD   LDX     #CLAIM-TEXT+2
        JSR     SAY
        JMP     FLOOD

GET     LDA     STATUS
        AND     #$08
        BEQ     GET
        LDA     DATA
        RTS

SAY     LDA     TEXT,X          ; a line that ends with a zero
        BEQ     SAID
        PHA
READY   LDA     STATUS
        AND     #$10
        BEQ     READY
        PLA
        STA     DATA
        INX
        BNE     SAY
SAID    RTS

TEXT    db      0
E7E5    asc     "00 14 34"
        db      13,10,0
A1A8    asc     "00 70 00"
        db      13,10,0
CLAIM   asc     "I WIN"
        db      13,10,0
