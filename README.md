# filler

Hello!

This project's goal is to beat bots in the game. My code will be in solution.


FOR THE DOCKER:
docker build -t filler .
docker run -v "$(pwd)/solution":/filler/solution -it filler


TO RUN MY CODE: ./linux_game_engine -f maps/map01 -p1 solution/slayer/target/release/slayer -p2 linux_robots/terminator

1. Make your changes in the solution/ folder on your host machine
2. Enter the running container (if you're still in it) or start a new one:
docker run -v "$(pwd)/solution":/filler/solution -it filler

3. Compile your bot inside the container:
# Inside container
cd solution
# Compile your code (example for C)
gcc slayer.c -o slayer
chmod +x slayer

4. Test it
./linux_game_engine -f maps/map01 -p1 solution/slayer/target/release/slayer -p2 linux_robots/terminator