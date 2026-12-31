// A stand-in that speaks UCI and knows no chess: it sends set answers.
// Its argument says how it behaves when it is asked for a move.
using System;
using System.Threading;

var how = args.Length > 0 ? args[0] : "ok";
while (Console.ReadLine() is string line)
{
    if (line == "uci")
        Console.WriteLine("id name stand-in\nuciok");
    else if (line == "isready")
        Console.WriteLine("readyok");
    else if (line == "quit")
        break;
    else if (line.StartsWith("go"))
    {
        if (how == "silence")
            Thread.Sleep(Timeout.Infinite);
        if (how == "crash")
            return 3;
        while (how == "flood")
            Console.WriteLine("info string more");
        if (how == "wrong-ruling")
            Console.WriteLine("I declare checkmate");
        Console.WriteLine("bestmove " + (how == "illegal" ? "a1a8" : "e7e5"));
    }
}
return 0;
