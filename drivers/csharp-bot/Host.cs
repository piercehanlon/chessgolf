// A UCI host for a bot written for Sebastian Lague's Chess-Challenge. The framework has
// no such program of its own: its matches run in a window. This one holds no chess. It
// hands the position and the moves to the framework's board, asks the bot, and prints the
// bot's answer, as GetBotMove() in the framework's ChallengeController.cs does. It
// generates no moves and judges neither a position nor a move. MIT licensed.
using System;
using System.Linq;
using ChessChallenge.API;
using ChessChallenge.Chess;

static class Host
{
    static void Main()
    {
        // The bot is the one class in the program that is a bot.
        Type botType = typeof(IChessBot).Assembly.GetTypes()
            .Single(type => type.IsClass && typeof(IChessBot).IsAssignableFrom(type));
        // The framework makes one bot for each game, which keeps its tables from move to move.
        IChessBot Fresh() => (IChessBot)Activator.CreateInstance(botType)!;
        IChessBot bot = Fresh();
        var board = new ChessChallenge.Chess.Board();
        board.LoadStartPosition();

        string? line;
        while ((line = Console.ReadLine()) != null)
        {
            string[] words = line.Split(' ', StringSplitOptions.RemoveEmptyEntries);
            if (words.Length == 0) continue;
            switch (words[0])
            {
                case "uci":
                    Console.WriteLine("id name " + botType.Name);
                    Console.WriteLine("uciok");
                    break;
                case "isready":
                    Console.WriteLine("readyok");
                    break;
                case "ucinewgame":
                    bot = Fresh();
                    break;
                case "position":
                    int moves = Array.IndexOf(words, "moves");
                    int end = moves < 0 ? words.Length : moves;
                    board = new ChessChallenge.Chess.Board();
                    if (words[1] == "fen") board.LoadPosition(string.Join(' ', words[2..end]));
                    else board.LoadStartPosition();
                    foreach (string name in words.Skip(end + 1))
                        board.MakeMove(MoveUtility.GetMoveFromUCIName(name, board), false);
                    break;
                case "go":
                    // The bot gets a clock. A time for one move is given to it as the
                    // time left on both clocks.
                    int Value(string key, int missing)
                    {
                        int at = Array.IndexOf(words, key);
                        return at < 0 ? missing : int.Parse(words[at + 1]);
                    }
                    int whole = Value("movetime", 60000);
                    bool white = board.IsWhiteToMove;
                    int mine = Value(white ? "wtime" : "btime", whole);
                    int theirs = Value(white ? "btime" : "wtime", whole);
                    var timer = new ChessChallenge.API.Timer(mine, theirs, mine, Value(white ? "winc" : "binc", 0));
                    ChessChallenge.API.Move move = bot.Think(new ChessChallenge.API.Board(board), timer);
                    // With no move, the framework's own name for that move is "Null".
                    Console.WriteLine("bestmove " + MoveUtility.GetMoveNameUCI(new ChessChallenge.Chess.Move(move.RawValue)));
                    break;
                case "quit":
                    return;
            }
        }
    }
}
