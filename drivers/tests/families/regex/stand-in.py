# A stand-in that knows no chess. It applies a list of replacements to each typed
# line and prints the result. The list to use is named on the command line.
import json
import re
import sys

how = sys.argv[1]
with open("stand-in.json") as file:
    rules = json.load(file)[how]
prompt = "Enter Your Move: "
print(prompt, end="", flush=True)
while True:
    state = input()
    for pattern, replacement in rules:
        state = re.sub(pattern, replacement, state)
    print(state, end="", flush=True)
    while how == "flood":
        print(state, end="")
    print(prompt, end="", flush=True)
