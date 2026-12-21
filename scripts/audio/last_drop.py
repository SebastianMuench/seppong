"""Seppong Game Over — Last Drop. Run in output/audio."""
import numpy as np
from scipy.signal import butter,sosfilt
from scipy.io.wavfile import write
R=44100
q=60/112.5
N=int(R*4.2)
mix=np.zeros((N,2))
rng=np.random.default_rng(413)
def place(start,x,pan=0):
 i=round(start*R)%N
 y=x[:,None]*np.sqrt([1-pan,1+pan])
 n=min(N-i,len(x))
 mix[i:i+n]+=y[:n]
 mix[:len(x)-n]+=y[n:]
def beat(s):
 return q*(s/4+.027*(s%2==1))
def pitch(n):return 440*2**((n-69)/12)
tau=2*np.pi
def note(s,n,l,kind,vol=1,pan=0):
 d=l*q/4
 t=np.arange(int((d+.24)*R))/R
 a=tau*pitch(n)*t
 if kind=='lead':
  a+=.16*np.sin(tau*5*t)*np.minimum(t*4,1)+.26*np.exp(-95*t)
  x=.123*(np.sin(a+.75*np.exp(-8*t)*np.sin(2*a))+.26*np.sin(2*a)+.21*np.sin(3*a)+.09*np.sin(5*a))
  x*=.65+.35*np.exp(-8*t)
 elif kind=='chord':
  x=.046*np.sin(a+(1.6*np.exp(-14*t)+.23)*np.sin(a*2.002))*np.exp(-5*t)
 elif kind=='bell':
  x=.065*(np.sin(a+1.4*np.exp(-14*t)*np.sin(a*3))+.16*np.sin(2.01*a))*np.exp(-5*t)
 elif kind=='bass':
  x=.21*(np.sin(a+.46*np.exp(-12*t)*np.sin(a))+.35*np.sin(2*a)+.16*np.sin(3*a)+.075*np.sin(5*a))*(.64+.36*np.exp(-12*t))
 x*=vol*np.minimum(t/.005,1)*np.exp(-np.maximum(t-d,0)*(55 if kind!='bell' else 24))
 place(beat(s),x,pan)
 if kind in ('lead','bell'):
  place(beat(s)+q*.75,x*.18,.47)
  place(beat(s)+q*1.5,x*.075,-.48)
# The first three notes of Cap Hop, then a slowing tumble into A minor.
for s,n,d in [(0,76,2),(3,79,.8),(4,81,1.8),(6,79,1.4),(8,76,1.6),(10,72,2),(13,71,2.4)]:
 note(s,n,d,'lead',.95)
for s,n,ch in [(0,41,[57,60,64]),(6,40,[55,59,64]),(10,38,[53,57,60]),(13,40,[56,59,62]),(17,33,[52,57,60])]:
 note(s,n,4 if s!=17 else 6,'bass',.74)
 for k,p in enumerate(ch):note(s,p,3,'chord',1.17,(-1)**k*.34)
# A little wobble as the last note sinks an octave.
t=np.arange(round(1.34*R))/R
u=np.clip((t-.18)/.77,0,1)
a=tau*np.cumsum(pitch(69)*2**(-u*u*(3-2*u)+.014*np.sin(31*t)))/R
x=np.sin(a)+.31*np.sin(3*a)+.14*np.sin(5*a)
place(beat(17),.125*x*np.minimum(1,t*120)*np.exp(-.95*t-14*np.maximum(0,t-.98)))
dry=mix.copy()
for delay,g in [(.045,.1),(.083,.068),(.146,.044),(.237,.032)]:
 k=int(delay*R)
 mix[k:]+=g*dry[:-k,::-1]
mix=np.tanh(1.2*mix)
mix*=.69/np.max(abs(mix))
mix=mix[:round(3.88*R)]
mix[-4410:]*=np.linspace(1,0,4410)[:,None]
write('last-drop.wav',R,(mix*32767).astype(np.int16))
