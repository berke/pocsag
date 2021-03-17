#!/bin/zsh

msgs=("InF1DbpizLcfyQsMb6gC9T/eMvlWuhdw6blBCRyzKaP7ZNpV4g=="
"pkWEDX0Fn5nSvz8/V+deXP1R1HW3ugG2cVc/tlmCM+VXwDJxZOG5CkyHKgoyYvWSkQ493d7czEzN4ENLd4vM5kVLAE72MNJ/7lN3OLR3bBpe"
"xEWEDamO2LMx9Hy9aEzovwF7MGOGmKD/uMmpybkI2R2KAj1zgH7Cp7JLkOdZVtgCDkGHHZRVdV6skb0itGnQdkSjj/S9UImgrQK3KxB2sA07"
"/0WEDcVR+OuvjlA4IsgP1262yej90T532ofveAZAyBvr6P23FQmQN7b1ra9F7YlWc+Zni9Ci7OEgfhPXZvPqlTqPLtOt0wvX2gT1CubH1Ct+"
"HkaEDWZtFlVSfMe3F0At9CuFc/uZl7+8uKKbuNGNS6OaD/aUWWrc5KofXmn9LC/GrcUAVA4Z2oQIE5BtvaWrIxM1dAZmew6rd7tc2oMQ89nW")

T0=$(date +%s -d '2014-01-01T00:00:00Z')

for ((i=1;i<=$#msgs;i++)) ; do
	echo "Message $i"
	echo -n "  Length: "; echo $msgs[i] | base64 -d | wc -c

	echo "  Hex dump:"
	echo $msgs[i] | base64 -d | xxd
	
	echo "  U32 dump:"
	echo $msgs[i] | base64 -d | od -t u4

	secs=$( echo $msgs[i] | base64 -d | dd bs=4 count=1 status=none | od -v -An -t u4 | tr -d ' ')
	echo "  Seconds: $secs"
	t=$(( secs + T0 ))

	echo -n "  Date: "; date -d @$t
done
