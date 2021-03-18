pkg load signal;

## Set carrier frequency [Hz]
f_carrier=1e6;

## Define deviation [Hz]
f_dev=9e3;

## Set baud rate [Hz]
baud=1200;

## Set simulation sampling rate [Hz]
f_S=20480000;

## Local oscillator [Hz]
f_lo=f_carrier;

## Set simulation time [s]
t_sim=0.1;

## Compute number of samples
m=floor(t_sim*f_S);

## Generate time vector
time=(0:m-1)'/f_S;

## Define one-based symbol indices
isym=1+floor(time*baud);

## Extract number of symbols
nsym=ibit(end);

## Generate some data (plus or minus one)
data=2*randi(2,nsym,1)-3;

## Generate baseband FSK signal
y0=cos(2*pi*(f_carrier+f_dev*data(isym)).*time);

## Some arbitrary phase for the LO
phi_lo=0.1234;

## Mixer
y1=y0.*exp(2*I*pi*f_lo*time+phi_lo);

## Bandwidth
bw=3.0*f_dev;

## Low-pass filter
[b,a]=butter(5,2*bw/f_S);

## Filter
y2=filter(b,a,y1);

## Downsample
decimation=10;
y3=y2(1:decimation:end);
