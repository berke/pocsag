#!/bin/zsh

set -e

u="tttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttt"

for ((k=1;k<=80;k++)) ; do
	#echo -n $u | cut -c1-$k | openssl enc -chacha20 -base64 -iv 11223344556677881122334455667788 -K 11223344556677881122334455667788 | tr -d '\n'
	echo -n " $k:"
	echo -n $u | cut -c1-$k | openssl enc -aes-128-cbc -iv 11223344556677881122334455667788 -K 11223344556677881122334455667788 | wc -c
	#echo -n $u | cut -c1-$k | openssl enc -aes-128-cbc -base64 -iter 1 -k 11223344556677881122334455667788 | tr -d '\n'
	echo
done
