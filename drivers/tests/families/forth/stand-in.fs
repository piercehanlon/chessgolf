\ A stand-in that knows no chess. It reads typed lines and, on "go", prints set
\ answers. HOW comes from the environment: ok, illegal, wrong-ruling, silence,
\ crash or flood.
create line 130 allot
: how? ( c-addr u -- flag ) s" HOW" getenv compare 0= ;
: answer
  s" ok" how? if ." Move found: e7e5" cr then
  s" illegal" how? if ." Move found: a1a8" cr then
  s" wrong-ruling" how? if ." Black is checkmated" cr ." Move found: e7e5" cr then
  s" crash" how? if 1 (bye) then
  s" flood" how? if begin ." flood" cr again then ;
: main
  ." ok" cr
  begin line 128 stdin read-line throw while
    line swap s" go" compare 0= if
      answer  s" silence" how? 0= if ." ok" cr then
    else ." ok" cr then
  repeat drop ;
main bye
