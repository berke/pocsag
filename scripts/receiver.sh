#!/bin/zsh

./receiver -i <(socat -u TCP4:127.0.0.1:1234 -) \
	   -0 466.050e6 \
	   -c 466.050e6 -c 466.075e6 -c 466.175e6 -c 466.20625e6 \
	   -o >(./mon.sh 1) -o >(./mon.sh 2) -o >(./mon.sh 3) -o >(./mon.sh 4) \
	   -S 1024000 -g 16384 -d 4 -n 1024 -p 256 -w 9e3
