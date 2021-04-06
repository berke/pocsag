graphics_toolkit("gnuplot");

## Hansen, "Rank deficient and discrete ill-posed problems"

## 1.4.1. "Sinusoids in Noise" test problem

m=100;     ## Number of samples
f_S=48000;  ## Sample rate [Hz]
f1=440.0;   ## First frequency [Hz]
f2=1111.0;  ## Second frequency [Hz]
a1=0.5;     ## First amplitude
a2=0.9;     ## Second amplitude
phi1=0.123; ## First phase
phi2=0.555; ## Second phase

ts=(0:2*m-1)'/f_S;
y1f=sin(2*pi*f1*ts+phi1);
y2f=sin(2*pi*f2*ts+phi2);
y1=y1f(1:m);
y2=y2f(1:m);

h1=hankel(y1,y1f(m:2*m-1));
h2=hankel(y2,y2f(m:2*m-1));
h=[h1 h2];

sigma=0.2;

e=sigma*randn(m,1);

y0=a1*y1+a2*y2;
y=y0+e;

beta=ols(y,h);

[hu,hs,hv]=svd(h);

eps=0.01;
lambdas=diag(hs);
iblambdas=find(lambdas>=eps*lambdas(1));
n=length(iblambdas);


hun=hu(:,1:n);
hsn=hs(1:n,1:n);
hvn=hv(:,1:n);

hn=hun*hsn*hvn';
