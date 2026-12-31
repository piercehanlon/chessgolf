-- A stand-in that knows no chess. It reads typed lines and prints set answers.
-- how comes from the command line: ok, illegal, wrong-ruling, silence, crash
-- or flood.
local how = arg[1]
while true do
   print("Your move: ")
   if not io.read() then break end
   if how == "ok" then print("My move:", "e7e5") end
   if how == "illegal" then print("My move:", "a1a8") end
   if how == "wrong-ruling" then print("You lost") print("My move:", "e7e5") end
   if how == "silence" then io.read() end
   if how == "crash" then error("stand-in crash") end
   if how == "flood" then while true do print("flood") end end
end
