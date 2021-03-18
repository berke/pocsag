## Define graphics toolkit
graphics_toolkit("gnuplot");

## Set sampling rate [Hz]
f_S=2048000;

## Set duration of simulated signal [s]
duration=0.5;

## Compute the required number of samples
m=floor(f_S*duration);

## Create a row vector of time values [s]
time=(0:m-1)'/f_S;

## Define the frequency for the local oscillator [Hz]
fc=1024;

## Compute the circular shift that is equivalent to multiplying by exp(i*2*pi*fc)
sh=floor(n*fc/f_S);

## Transmission carriers [Hz]
fs=[1111]; # 1200 1250 1500 2000 2400];

## Bandwidth for low-pass filter
bw=300;

## Compute simulated baseband signal
x=sum(0.3*cos(2*pi*time*fs),2);

## Save as a WAV file
audiowrite("/tmp/test.wav",x,f_S);

## Define the FFT size n
n=4096;

## Compute the number p of blocks
p=floor(m/n);

## Translate the baseband signal using our local oscillator
x2=x.*exp(2*I*pi*time*fc);

## Reshape the input into p columns of size n.  Each column is a block
y=reshape(x(1:p*n),[n,p]);
y2=reshape(x2(1:p*n),[n,p]);

## Compute the FFT frequencies [Hz]
fqs=[0:n/2 n/2-1:-1:1]*f_S/n;

## Perform independent FFTs on the columns
yf=shift(fft(y),sh);
y2f=fft(y2);

## Define a boxcar filter with zero coefficients except for
## frequencies below the bandwidth
bf=fqs <= bw;

## This is the wrong way to do it -- overlap and add is not properly
## applied
##
## Apply filter and perform indendent inverse DFTs on the columns and
## concatenate the result.
z0=reshape(ifft(bf' .* yf),[p*n,1]);

## Save the result as a WAV file.  It will have artefacts.
audiowrite("/tmp/test2.wav",real(z0),f_S);

## This is the proper way to do it

## First, zero-pad the blocks on the left and on the right
## into blocks (columns) of size 2*n
yx=[zeros(n/2,p);y;zeros(n/2,p)];

## Compute the required shift for size 2*n FFTs
shx=floor(2*n*fc/f_S);

## Perform size 2*n FFTs on the columns and shift
yxf=shift(fft(yx),shx);

## Compute the FFT frequencies for the new block size of 2*n
fqsx=[0:n n-1:-1:1]*f_S/(2*n);

## Define our boxcar filter for the extended block size
bfx=fqsx <= bw;

## Apply the filter and perform inverse FFTs
z1x=ifft(bfx' .* yxf);

## This is the trickiest part: properly add the results
##
## We have the following parts
## - The leftmost n/2 columns (a)
## - The middle n columns (b)
## - The rightmost n/2 columns (c)
##
## | a1 | b1 | c1 |
## | a2 | b2 | c2 |
## | a3 | b3 | c3 |
## ...
## | ap | bp | cp |
##
## Because our filter is non-deterministic, we have "pre-ringing" and
## "post-ringing"
##
## In other words, the equivalent convolution kernel extends into the
## past and into the future.  At most n/2 into the past, and at most n/2 into the
## future.
##
## The past of b1 is a1, and the future of b1 is c1.
##
## The chunk b2 is affected by the future of b1 and by its own past.
##
## Thus we have to add :
## - a1 to b1
## - c1 and a2 to b2
## - c2 and a3 to b3
## and so on.
##
## This is done below.
z1y=z1x(n/2+1:n/2+n,1:end) + ...
    [ [zeros(n/2,1) z1x(n/2+n+1:2*n,1:end-1) ] ; [z1x(1:n/2,2:end) zeros(n/2,1)] ];

## Reshape the result into a real array
z1=reshape(real(z1y),[p*n,1]);

## While we are at it, we can decimate
decim=8;

## Save as a WAV file, which should have no artefacts
audiowrite("/tmp/test3.wav",z1(1:decim:end),f_S/decim);
