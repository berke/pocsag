graphics_toolkit("gnuplot");
f_S=48000;
duration=5.0;
m=floor(f_S*duration);
time=(0:m-1)'/f_S;
fc=1100;
fs=[440 800 1200 1250 1500 2000 2400];
bw=300;
x=sum(0.01*cos(2*pi*time*fs),2);
audiowrite("/tmp/test.wav",x,f_S);
n=4096;
p=floor(m/n);

x2=x.*exp(2*I*pi*time*fc);

y=reshape(x2(1:p*n),[n,p]);
fqs=[0:n/2 n/2-1:-1:1]*f_S/n;

yf=fft(y);
bf=fqs <= bw;
z0=reshape(ifft(bf' .* yf),[p*n,1]);
audiowrite("/tmp/test2.wav",real(z0),f_S);

yx=[zeros(n/2,p);y;zeros(n/2,p)];
yxf=fft(yx);
fqsx=[0:n n-1:-1:1]*f_S/(2*n);
bfx=fqsx <= bw;
z1x=ifft(bfx' .* yxf);
z1y=z1x(n/2+1:n/2+n,1:end) + [ [zeros(n/2,1) z1x(n/2+n+1:2*n,1:end-1) ] ; [z1x(1:n/2,2:end) zeros(n/2,1)] ];
z1=reshape(real(z1y),[p*n,1]);
audiowrite("/tmp/test3.wav",z1,f_S);
