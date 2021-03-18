#!/bin/zsh

T0=$(($(date +%s -d '2014-01-01T00:00:00Z') - 3600))

while read ts msg0 ; do
    msg=$(echo -n $msg0 | sed -Ee 's/<EOT><EOT>(<NUL>)*$//')
    
    len=$(echo $msg | base64 -d | wc -c)
    echo "  Length: $len"

    echo "  Hex dump:"
    echo $msg | base64 -d | xxd
    
    # echo "  U32 dump:"
    # echo $msg | base64 -d | od -t u4

    secs=$( echo $msg | base64 -d | dd bs=4 count=1 status=none | od -v -An -t u4 | tr -d ' ')
    echo "  Seconds: $secs"
    t=$(( secs + T0 ))

    echo -n "  Encoded date: "; date -d @$t

    echo "  Received: $ts"
    echo -n "  Date: "; date -d @$ts

    case $len in
	39)
	    key=$(echo $msg | base64 -d | dd bs=4 skip=1 count=8 status=none | od -v -An -t x1 | tr -d '\n ')
	    echo "  Key: $key"
	    ;;
	*)
	    iv=$(echo $msg |
		     base64 -d |
		     dd bs=16 count=1 status=none | od -v -A n -t x1 | tr -d '\n ')
	    echo "  IV: $iv"
	    echo "  Message"
	    echo $msg |
		base64 -d |
		dd bs=16 skip=1 count=$(( (len-17)/16 )) status=none |
		openssl enc -d -aes-256-cbc -iv $iv -K $key -nopad |
		xxd
	    ;;
    esac
done
