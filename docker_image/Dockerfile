FROM rust:latest

COPY ./maps			        /filler/maps
COPY ./linux_robots		    /filler/linux_robots
COPY ./m1_robots		    /filler/m1_robots
COPY ./linux_game_engine	/filler/linux_game_engine
COPY ./m1_game_engine	    /filler/m1_game_engine

# RUN chmod +x /filler/linux_game_engine
# RUN chmod +x /filler/linux_robots/bender
# RUN chmod +x /filler/linux_robots/terminator
# RUN chmod +x /filler/linux_robots/h2_d2
# RUN chmod +x /filler/linux_robots/wall_e

WORKDIR /filler/

ENTRYPOINT /bin/bash
