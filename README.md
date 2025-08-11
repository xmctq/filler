# filler

Hello!

This project's goal is to beat bots in the game. My code will be in solution and I called it slayer.


To build and run the docker:

docker build -t filler .

docker run -v "$(pwd)/solution":/filler/solution -it filler

EXAMPLE ON MY DEVICE: 

docker run -v "D:\RebootFiles\Reboot-Projects\15-filler\filler\docker_image\solution:/filler/solution" -it filler

TO RUN MY CODE against a bot: 

./linux_game_engine -f maps/map01 -p1 solution/slayer/target/release/slayer -p2 linux_robots/bender

./linux_game_engine -f maps/map01 -p1 linux_robots/bender -p2 solution/slayer/target/release/slayer

NOTE:
If you want to make changes to the solution, first go to the solution and make changes then compile it using "cargo build --release" (make sure to do this on linux or wsl device), and finally just go run it as discused above.