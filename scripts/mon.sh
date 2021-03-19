#!/bin/sh

x=$1
mkdir -p pocsag$x
cd pocsag$x
~/compile/multimon-ng/build/multimon-ng -v 3 -b 2 -t raw -a POCSAG1200 $OPTS -q /dev/stdin \
                                --label CH$x \
                                --timestamp 2>&1 | tee -a pocsag$x.log
