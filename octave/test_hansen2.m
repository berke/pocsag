graphics_toolkit("gnuplot");

## Hansen, "Rank deficient and discrete ill-posed problems"

## 1.4.2. One-dimensional image restoration model "shaw"

a1=2;
a2=1;
c1=6;
c2=2;
t1=0.8;
t2=-0.5;

function [y]=ker(s,t)
  u=pi*(sin(s)+sin(t));
  y=(cos(s)+cos(t)).^2.*(sinc(u)).^2;
endfunction

function [y]=f(t,a1,a2,c1,c2,t1,t2)
  y=a1*exp(-c1.*(t-t1).^2)+a2*exp(-c2.*(t-t2).^2);
endfunction

# int -pi/2^pi/2 K(s,t) f(t) dt = g(s)

## g - RHS
## K - kernel
## loking for f

n=200;
ts=linspace(-pi/2,pi/2,n)';
ss=linspace(-pi/2,pi/2,n)';
A=zeros(n,n);
for j=1:n
  A(:,j)=ker(ss,ts(j));
end

x0=f(ts,a1,a2,c1,c2,t1,t2);
b0=A*x0;

sigma=0.01;
e=sigma*randn(n,1);
b=b0+e;

## Ordinary LS will not work

x_est_LS=ols(b,A);

## SVD

[AU,AL,AV]=svd(A);
epsilon=0.001;
lambdas=diag(AL);
p=max(find(lambdas>=epsilon*lambdas(1)));

x_est_TSVD=AV(:,1:p)*diag(1./lambdas(1:p))*AU(:,1:p)'*b;

G=AV(:,1:p)*diag(1./lambdas(1:p))*AU(:,1:p)';
