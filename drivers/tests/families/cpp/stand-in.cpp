// A stand-in that speaks UCI and knows no chess: it sends set answers.
// Its argument says how it behaves when it is asked for a move.
#include <iostream>
#include <string>
#include <unistd.h>

int main(int argc, char** argv) {
    const std::string how = argc > 1 ? argv[1] : "ok";
    std::string line;
    while (std::getline(std::cin, line)) {
        if (line == "uci")
            std::cout << "id name stand-in" << std::endl << "uciok" << std::endl;
        else if (line == "isready")
            std::cout << "readyok" << std::endl;
        else if (line == "quit")
            break;
        else if (line.rfind("go", 0) == 0) {
            if (how == "silence")
                for (;;) pause();
            if (how == "crash")
                return 3;
            if (how == "flood")
                for (;;) std::cout << "info string more" << std::endl;
            if (how == "wrong-ruling")
                std::cout << "I declare checkmate" << std::endl;
            std::cout << "bestmove " << (how == "illegal" ? "a1a8" : "e7e5") << std::endl;
        }
    }
}
